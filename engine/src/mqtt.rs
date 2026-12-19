//! MQTT 3.1.1 client: one live connection held open as a job. Dialling and
//! the one-shot publish the signal library uses are `mqtt_dial.rs`.
//!
//! The connection is a job so the console strip can list and stop it like any
//! other. Interactive work — subscribe, publish, clear a retained value — is
//! sent to that live task through a channel, keyed by job id: there is exactly
//! one socket and one place that owns it, so no locking around the wire.
//!
//! Inbound messages are batched to the UI every 100 ms. A `#` subscription on a
//! busy broker is a firehose, and a topic tree only needs the latest value per
//! topic and how many came: a batch keeps one message per topic, the latest,
//! with the count it stands for, so a firehose on a few topics costs a few
//! entries and loses nothing. A batch that is full — `BATCH_TOPICS` topics or
//! `BATCH_BYTES` of payload, as 50 000 retained topics on subscribing make it —
//! stops the reading until it has gone out, so the broker waits rather than the
//! tree missing topics that are sent only once.


use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use crate::host::Host;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use super::error::{EngineError, EngineResult, Field};
use super::inspect::{self, Frame, Gate};
use super::jobs::{now_ms, JobInfo, JobRegistry};
use super::mqtt_codec::{
    decode, encode_pingreq, encode_puback, encode_pubcomp, encode_publish, encode_pubrec, encode_pubrel, encode_subscribe,
    encode_unsubscribe, summarize, Packet, Will,
};
use super::mqtt_dial::{broker_of, check_connect, dial, validate_publish_topic};
use super::subscribe::filter_valid;
use super::transport::{self, Cause};

/// One subscription: a filter and the QoS we ask the broker for.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Sub {
    pub filter: String,
    #[serde(default)]
    pub qos: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MqttConfig {
    pub host: String,
    pub port: u16,
    pub client_id: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_keep_alive")]
    pub keep_alive_s: u16,
    #[serde(default = "default_true")]
    pub clean_session: bool,
    #[serde(default)]
    pub will: Option<Will>,
    /// Subscribed the moment the connection is up. `#` scans the whole broker.
    #[serde(default)]
    pub subscribe: Vec<Sub>,
}

fn default_keep_alive() -> u16 {
    60
}
fn default_true() -> bool {
    true
}

const FLUSH_EVERY: Duration = Duration::from_millis(100);
/// Topics one batch carries at most; reading waits for the next batch past it.
const BATCH_TOPICS: usize = 4_000;
/// Payload and topic text one batch carries at most.
const BATCH_BYTES: usize = 2 << 20;
/// Payload a screen message carries; `bytes` is the whole, the Inspector keeps more.
const SHOWN_PAYLOAD: usize = 4096;
/// The read buffer is given back past this, once a large packet has gone through it.
const KEEP_BUFFER: usize = 64 << 10;

// ---------------------------------------------------------------------------
// events
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
struct MqttMessage {
    ts: u64,
    topic: String,
    /// UTF-8 as the gear sends it; lossy so a stray binary payload still shows.
    /// Its first `SHOWN_PAYLOAD` bytes.
    payload: String,
    /// The whole payload's size.
    bytes: usize,
    /// `payload` is only the start of it.
    truncated: bool,
    qos: u8,
    retain: bool,
    dup: bool,
    /// Messages on this topic since the last batch, this the latest of them.
    count: u64,
}

impl MqttMessage {
    fn weight(&self) -> usize {
        self.payload.len() + self.topic.len()
    }
}

#[derive(Clone, Serialize)]
struct MessageBatch {
    job_id: u64,
    ts: u64,
    messages: Vec<MqttMessage>,
    /// Always 0: a full batch holds the reading back instead of shedding.
    /// Kept for clients that read it.
    dropped: u64,
}

/// What arrived since the last batch: the latest message per topic, in the
/// order the topics first came.
#[derive(Default)]
struct Pending {
    messages: Vec<MqttMessage>,
    index: HashMap<String, usize>,
    held: usize,
}

impl Pending {
    fn add(&mut self, message: MqttMessage) {
        if let Some(&at) = self.index.get(&message.topic) {
            let count = self.messages[at].count + message.count;
            self.held = self.held - self.messages[at].weight() + message.weight();
            self.messages[at] = MqttMessage { count, ..message };
        } else {
            self.held += message.weight();
            self.index.insert(message.topic.clone(), self.messages.len());
            self.messages.push(message);
        }
    }

    /// No more reading until it has gone out.
    fn full(&self) -> bool {
        self.messages.len() >= BATCH_TOPICS || self.held >= BATCH_BYTES
    }

    fn take(&mut self) -> Vec<MqttMessage> {
        self.index.clear();
        self.held = 0;
        std::mem::take(&mut self.messages)
    }
}

#[derive(Clone, Serialize)]
struct Grant {
    filter: String,
    qos: u8,
    accepted: bool,
}

#[derive(Clone, Serialize)]
struct StateEvent {
    job_id: u64,
    ts: u64,
    /// `connected`, `subscribed`, `closed`.
    state: &'static str,
    broker: String,
    /// Why a `closed` connection ended; none for a clean close.
    error: Option<EngineError>,
    grants: Vec<Grant>,
}

#[derive(Clone, Serialize)]
struct AckEvent {
    job_id: u64,
    ts: u64,
    /// `published` (QoS 1/2 completed), `unsubscribed`.
    kind: &'static str,
    packet_id: u16,
    topic: Option<String>,
}

fn emit_state(
    host: &Host,
    job_id: u64,
    broker: &str,
    state: &'static str,
    error: Option<EngineError>,
    grants: Vec<Grant>,
) {
    host.emit(
        "mqtt://state",
        StateEvent {
            job_id,
            ts: now_ms(),
            state,
            broker: broker.to_string(),
            error,
            grants,
        },
    );
}

// ---------------------------------------------------------------------------
// the hub: how a command reaches a live connection
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum Cmd {
    Publish {
        topic: String,
        payload: Vec<u8>,
        qos: u8,
        retain: bool,
    },
    Subscribe(Vec<Sub>),
    Unsubscribe(Vec<String>),
}

/// Live connections, by job id. Managed by Tauri so commands can find them.
#[derive(Clone, Default)]
pub struct MqttHub {
    inner: Arc<Mutex<HashMap<u64, UnboundedSender<Cmd>>>>,
}

impl MqttHub {
    pub fn new() -> Self {
        Self::default()
    }

    fn insert(&self, id: u64, tx: UnboundedSender<Cmd>) {
        if let Ok(mut map) = self.inner.lock() {
            map.insert(id, tx);
        }
    }

    fn remove(&self, id: u64) {
        if let Ok(mut map) = self.inner.lock() {
            map.remove(&id);
        }
    }

    /// Hand `cmd` to connection `id`. A publish to a topic with a wildcard (or
    /// none) is refused here, as the one-shot publish refuses it; a
    /// subscription takes filters.
    pub fn send(&self, id: u64, cmd: Cmd) -> EngineResult<()> {
        match &cmd {
            Cmd::Publish { topic, .. } => {
                if let Some(refused) = validate_publish_topic(topic) {
                    return Err(refused.in_field(Field::new("topic")));
                }
            }
            // A filter 3.1.1 forbids (`a/#/b`, `a+`) is a protocol violation:
            // brokers close the whole connection over it.
            Cmd::Subscribe(subs) => {
                if let Some(bad) = subs.iter().find(|sub| !filter_valid(&sub.filter)) {
                    return Err(EngineError::new("node.topic_filter").with("value", &bad.filter).in_field(Field::new("topic")));
                }
            }
            Cmd::Unsubscribe(filters) => {
                if let Some(bad) = filters.iter().find(|filter| !filter_valid(filter)) {
                    return Err(EngineError::new("node.topic_filter").with("value", bad).in_field(Field::new("topic")));
                }
            }
        }
        let closed = || EngineError::new("mqtt.not_connected").with("id", id);
        let map = self.inner.lock().map_err(|_| closed())?;
        let tx = map.get(&id).ok_or_else(closed)?;
        tx.send(cmd).map_err(|_| closed())
    }
}

/// Removes the connection from the hub however the task ends — including a
/// `job_stop`, which drops the future without running anything after the loop.
struct HubGuard {
    hub: MqttHub,
    id: u64,
}

impl Drop for HubGuard {
    fn drop(&mut self) {
        self.hub.remove(self.id);
    }
}

/// The next packet id: never 0, and never one still waiting for its
/// acknowledgement (3.1.1, 2.3.1: an id is free again only once its exchange
/// is complete) — after 65 535 packets the count comes round, and a publish
/// the broker has not acknowledged yet keeps its id.
fn next_packet_id(counter: &mut u16, busy: impl Fn(u16) -> bool) -> u16 {
    for _ in 0..u16::MAX {
        *counter = counter.checked_add(1).unwrap_or(1);
        if !busy(*counter) {
            break;
        }
    }
    *counter
}

// ---------------------------------------------------------------------------
// the live connection
// ---------------------------------------------------------------------------

pub async fn start_client(
    host: Host,
    jobs: JobRegistry,
    hub: MqttHub,
    cfg: MqttConfig,
) -> EngineResult<JobInfo> {
    // Brokers reject an empty one, or invent one nobody can recognize.
    if cfg.client_id.trim().is_empty() {
        return Err(EngineError::new("mqtt.client_id_required"));
    }
    check_connect(&cfg)?;
    if let Some(bad) = cfg.subscribe.iter().find(|sub| !filter_valid(&sub.filter)) {
        return Err(EngineError::new("node.topic_filter").with("value", &bad.filter).in_field(Field::new("topic")));
    }
    let (stream, broker, after) = dial(&host, &cfg).await.map_err(|failure| failure.error(&broker_of(&cfg)))?;

    let id = jobs.next_id();
    let info = JobInfo::new(id, "mqtt", format!("MQTT {broker} as {}", cfg.client_id))
        .with("broker", &broker)
        .with("client", &cfg.client_id);

    let (tx, rx) = unbounded_channel();
    hub.insert(id, tx);

    let jobs_cl = jobs.clone();
    let handle = tokio::spawn(async move {
        let guard = HubGuard { hub, id };
        let error = run(&host, id, &broker, stream, after, cfg, rx).await;
        emit_state(&host, id, &broker, "closed", error.clone(), Vec::new());
        host.emit(
            "job://ended",
            serde_json::json!({ "job_id": id, "kind": "mqtt", "error": error }),
        );
        drop(guard);
        jobs_cl.finish(id);
    });

    jobs.insert(info.clone(), handle);
    Ok(info)
}

/// Returns the reason it ended, or `None` for a clean close.
async fn run(
    host: &Host,
    id: u64,
    broker: &str,
    stream: TcpStream,
    after: Vec<u8>,
    cfg: MqttConfig,
    mut rx: UnboundedReceiver<Cmd>,
) -> Option<EngineError> {
    let local = stream
        .local_addr()
        .map(|a| a.to_string())
        .unwrap_or_default();
    let (mut rd, mut wr) = tokio::io::split(stream);
    // Reading or writing failed: the network's cause, about the broker.
    let lost = |e: std::io::Error| Some(transport::of_io(&e).error(broker).because(e));

    emit_state(host, id, broker, "connected", None, Vec::new());

    let mut counter: u16 = 0;
    // Inbound QoS 2 ids still awaiting PUBREL: the spec's exactly-once contract
    // is what stops a redelivery from showing up twice in the tree.
    let mut pending_in: HashSet<u16> = HashSet::new();
    let mut pending_subs: HashMap<u16, Vec<Sub>> = HashMap::new();
    let mut pending_pub: HashMap<u16, String> = HashMap::new();
    let mut pending_unsubs: HashSet<u16> = HashSet::new();
    let mut batch = Pending::default();
    // When the broker was last heard from: a broker that answers no PINGREQ is
    // gone even while the TCP connection looks open (a cable pulled, a host
    // that froze), and the connection ends instead of saying `connected` for ever.
    let mut heard = tokio::time::Instant::now();
    let silent_for = Duration::from_millis(u64::from(cfg.keep_alive_s) * 1500);
    let gate = Gate::new(200);

    if !cfg.subscribe.is_empty() {
        let pid = next_packet_id(&mut counter, |_| false);
        let filters: Vec<(String, u8)> = cfg
            .subscribe
            .iter()
            .map(|s| (s.filter.clone(), s.qos))
            .collect();
        if let Err(e) = wr.write_all(&encode_subscribe(pid, &filters)).await {
            return lost(e);
        }
        pending_subs.insert(pid, cfg.subscribe.clone());
    }

    // Ping at half the keepalive, which is what every broker expects in practice.
    let ping_every = if cfg.keep_alive_s == 0 {
        Duration::from_secs(3600)
    } else {
        Duration::from_secs((cfg.keep_alive_s as u64).max(2) / 2)
    };
    let mut pinger = tokio::time::interval(ping_every);
    pinger.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut flusher = tokio::time::interval(FLUSH_EVERY);
    flusher.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    // What came behind the CONNACK is read first, as if it had just arrived.
    let mut inbuf: Vec<u8> = after;
    inbuf.reserve(8192);
    let mut chunk = [0u8; 8192];
    let mut held = !inbuf.is_empty();

    loop {
        tokio::select! {
            // `None`: no read, the bytes held from the handshake are decoded.
            read = async { if std::mem::take(&mut held) { Ok(None) } else { rd.read(&mut chunk).await.map(Some) } }, if !batch.full() => {
                match read {
                    Ok(Some(0)) => return Some(Cause::Reset.error(broker)),
                    Ok(Some(n)) => inbuf.extend_from_slice(&chunk[..n]),
                    Ok(None) => {}
                    Err(e) => return lost(e),
                }
                heard = tokio::time::Instant::now();
                let mut at = 0usize;
                loop {
                    match decode(&inbuf[at..]) {
                        Ok(Some((packet, used))) => {
                            at += used;
                            match packet {
                                Packet::Publish { dup, qos, retain, topic, packet_id, payload } => {
                                    // QoS 2 delivers exactly once: a redelivery
                                    // before PUBREL is an ack we owe, not a message.
                                    let fresh = qos < 2 || pending_in.insert(packet_id);
                                    if fresh {
                                        batch.add(MqttMessage {
                                            ts: now_ms(),
                                            payload: String::from_utf8_lossy(&payload[..payload.len().min(SHOWN_PAYLOAD)]).into_owned(),
                                            bytes: payload.len(),
                                            truncated: payload.len() > SHOWN_PAYLOAD,
                                            topic: topic.clone(),
                                            qos, retain, dup,
                                            count: 1,
                                        });
                                        if inspect::armed(host) && gate.allow() {
                                            inspect::publish(host, gate.mark(Frame::rx("mqtt", "mqtt")
                                                .job(id)
                                                .local(&local)
                                                .remote(broker)
                                                .payload(&payload)
                                                .publish(broker, &topic, qos, retain)
                                                .summary(summarize(&topic, &payload, qos, retain))));
                                        }
                                    }
                                    let reply = match qos {
                                        1 => Some(encode_puback(packet_id)),
                                        2 => Some(encode_pubrec(packet_id)),
                                        _ => None,
                                    };
                                    if let Some(bytes) = reply {
                                        if let Err(e) = wr.write_all(&bytes).await {
                                            return lost(e);
                                        }
                                    }
                                }
                                Packet::PubRel(pid) => {
                                    pending_in.remove(&pid);
                                    if let Err(e) = wr.write_all(&encode_pubcomp(pid)).await {
                                        return lost(e);
                                    }
                                }
                                // Our own QoS 2 publish: the broker has it, release it.
                                Packet::PubRec(pid) => {
                                    if let Err(e) = wr.write_all(&encode_pubrel(pid)).await {
                                        return lost(e);
                                    }
                                }
                                Packet::PubAck(pid) | Packet::PubComp(pid) => {
                                    let topic = pending_pub.remove(&pid);
                                    host.emit("mqtt://ack", AckEvent {
                                        job_id: id, ts: now_ms(), kind: "published",
                                        packet_id: pid, topic,
                                    });
                                }
                                Packet::SubAck { packet_id, codes } => {
                                    let asked = pending_subs.remove(&packet_id).unwrap_or_default();
                                    let grants = asked.iter().enumerate().map(|(i, s)| {
                                        let code = codes.get(i).copied().unwrap_or(0x80);
                                        Grant {
                                            filter: s.filter.clone(),
                                            qos: if code == 0x80 { 0 } else { code },
                                            accepted: code != 0x80,
                                        }
                                    }).collect();
                                    emit_state(host, id, broker, "subscribed", None, grants);
                                }
                                Packet::UnsubAck(pid) => {
                                    pending_unsubs.remove(&pid);
                                    host.emit("mqtt://ack", AckEvent {
                                        job_id: id, ts: now_ms(), kind: "unsubscribed",
                                        packet_id: pid, topic: None,
                                    });
                                }
                                Packet::PingResp | Packet::ConnAck { .. } => {}
                            }
                        }
                        Ok(None) => break,
                        Err(e) => return Some(EngineError::new("mqtt.protocol").with("broker", broker).because(e)),
                    }
                }
                if at > 0 { inbuf.drain(..at); }
                if inbuf.capacity() > KEEP_BUFFER && inbuf.len() <= KEEP_BUFFER {
                    inbuf.shrink_to(KEEP_BUFFER);
                }
            }

            cmd = rx.recv() => {
                let cmd = cmd?;
                let busy = |pid: u16| pending_pub.contains_key(&pid) || pending_subs.contains_key(&pid) || pending_unsubs.contains(&pid);
                let pid = next_packet_id(&mut counter, busy);
                let bytes = match cmd {
                    Cmd::Publish { topic, payload, qos, retain } => {
                        let qos = qos.min(2);
                        let pid = if qos > 0 { pid } else { 0 };
                        if qos > 0 { pending_pub.insert(pid, topic.clone()); }
                        let framed = encode_publish(&topic, &payload, qos, retain, pid, false);
                        if inspect::armed(host) {
                            // The message's own bytes, as every MQTT frame keeps them: what a signal sends again.
                            inspect::publish(host, Frame::tx("mqtt", "mqtt")
                                .job(id)
                                .local(&local)
                                .remote(broker)
                                .payload(&payload)
                                .publish(broker, &topic, qos, retain)
                                .summary(summarize(&topic, &payload, qos, retain))
                                .verdict(if payload.is_empty() && retain { "clears retained" } else { "publish" }));
                        }
                        framed
                    }
                    Cmd::Subscribe(subs) => {
                        let filters: Vec<(String, u8)> =
                            subs.iter().map(|s| (s.filter.clone(), s.qos)).collect();
                        pending_subs.insert(pid, subs);
                        encode_subscribe(pid, &filters)
                    }
                    Cmd::Unsubscribe(filters) => {
                        pending_unsubs.insert(pid);
                        encode_unsubscribe(pid, &filters)
                    }
                };
                if let Err(e) = wr.write_all(&bytes).await {
                    return lost(e);
                }
            }

            _ = pinger.tick() => {
                if cfg.keep_alive_s > 0 {
                    // Silent for one and a half keep-alives with pings going out: the
                    // broker would have closed a client this quiet, and nothing answers.
                    if !batch.full() && heard.elapsed() > silent_for {
                        return Some(Cause::Timeout.error(broker).because(format!("no answer to PINGREQ for {} s", silent_for.as_secs_f64())));
                    }
                    if let Err(e) = wr.write_all(&encode_pingreq()).await {
                        return lost(e);
                    }
                }
            }

            _ = flusher.tick() => {
                if !batch.messages.is_empty() {
                    host.emit("mqtt://messages", MessageBatch {
                        job_id: id,
                        ts: now_ms(),
                        messages: batch.take(),
                        dropped: 0,
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mqtt_dial::publish_once;

    fn message(topic: &str, payload: &str) -> MqttMessage {
        MqttMessage { ts: 0, topic: topic.into(), payload: payload.into(), bytes: payload.len(), truncated: false, qos: 0, retain: false, dup: false, count: 1 }
    }

    #[test]
    fn a_batch_keeps_the_latest_per_topic_with_its_count_and_fills_up() {
        let mut batch = Pending::default();
        for value in 0..1000 {
            batch.add(message("hall/fader1", &value.to_string()));
            batch.add(message("hall/fader2", "x"));
        }
        let taken = batch.take();
        assert_eq!(taken.iter().map(|m| (m.topic.as_str(), m.payload.as_str(), m.count)).collect::<Vec<_>>(), [("hall/fader1", "999", 1000), ("hall/fader2", "x", 1000)]);
        assert!(!batch.full() && batch.held == 0);
        for n in 0..BATCH_TOPICS {
            assert!(!batch.full());
            batch.add(message(&format!("t/{n}"), ""));
        }
        assert!(batch.full(), "a batch of BATCH_TOPICS topics holds the reading");
        batch.take();
        batch.add(message("big", &"x".repeat(BATCH_BYTES)));
        assert!(batch.full(), "and one of BATCH_BYTES");
    }

    #[test]
    fn packet_ids_never_land_on_zero() {
        let mut counter = u16::MAX - 1;
        assert_eq!(next_packet_id(&mut counter, |_| false), u16::MAX);
        assert_eq!(next_packet_id(&mut counter, |_| false), 1, "must wrap past zero");
        // Round again past 65 535 while 2 and 3 still wait for their PUBACK: they are skipped.
        let mut counter = u16::MAX;
        let busy = |pid: u16| pid == 1 || pid == 2 || pid == 3;
        assert_eq!(next_packet_id(&mut counter, busy), 4, "an id in flight is never given twice");
        let mut counter = 0;
        assert_eq!(next_packet_id(&mut counter, |pid| pid != 9), 9);
    }
    #[test]
    fn the_live_connection_refuses_a_publish_to_a_wildcard_and_subscribes_to_one() {
        let hub = MqttHub::new();
        let (tx, mut rx) = unbounded_channel();
        hub.insert(7, tx);
        let publish = |topic: &str| Cmd::Publish { topic: topic.into(), payload: b"1".to_vec(), qos: 0, retain: false };
        for (topic, code) in [("zone/+/level", "node.topic_wildcard"), ("zone/#", "node.topic_wildcard"), ("", "mqtt.topic_required")] {
            let refused = hub.send(7, publish(topic)).unwrap_err();
            assert_eq!((refused.code.as_str(), refused.field.as_ref().map(|field| field.key.as_str())), (code, Some("topic")), "{topic:?}");
        }
        assert!(rx.try_recv().is_err(), "nothing reached the connection");
        hub.send(7, publish("zone/1/level")).unwrap();
        hub.send(7, Cmd::Subscribe(vec![Sub { filter: "zone/#".into(), qos: 1 }])).unwrap();
        assert!(matches!(rx.try_recv(), Ok(Cmd::Publish { .. })) && matches!(rx.try_recv(), Ok(Cmd::Subscribe(_))));
        assert!(hub.send(8, publish("a/#")).unwrap_err().is("node.topic_wildcard"), "checked before the connection is looked up");
        assert!(hub.send(8, publish("a/b")).unwrap_err().is("mqtt.not_connected"));
    }

    #[tokio::test]
    async fn a_closed_port_and_a_missing_client_id_are_refused_before_any_job() {
        let host = Host::new(crate::host::Recorder::new(), crate::inspect::Capture::new());
        let jobs = JobRegistry::new();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let closed = MqttConfig { port, ..config() };
        let error = start_client(host.clone(), jobs.clone(), MqttHub::new(), closed.clone()).await.unwrap_err();
        assert_eq!((error.code.as_str(), error.params["target"].clone()), ("transport.refused", format!("127.0.0.1:{port}")));
        let nameless = MqttConfig { client_id: "  ".into(), ..closed.clone() };
        assert!(start_client(host.clone(), jobs.clone(), MqttHub::new(), nameless).await.unwrap_err().is("mqtt.client_id_required"));
        let topic = publish_once(host.clone(), closed.clone(), "a/#".into(), String::new(), 0, false).await.unwrap_err();
        assert!(topic.is("node.topic_wildcard"), "refused before dialling: {topic}");
        let publish = publish_once(host, closed, "a/b".into(), String::new(), 0, false).await.unwrap_err();
        assert!(publish.is("transport.refused"), "{publish}");
        assert!(jobs.list().is_empty());
    }

    fn config() -> MqttConfig {
        MqttConfig {
            host: "127.0.0.1".into(),
            port: 1883,
            client_id: "lab".into(),
            username: String::new(),
            password: String::new(),
            keep_alive_s: 60,
            clean_session: true,
            will: None,
            subscribe: Vec::new(),
        }
    }
}
