//! Broadcast / multicast fan-out: sends a payload (OSC, text or raw hex) to
//! many destinations at once — an explicit list, a broadcast address
//! (`SO_BROADCAST`), a multicast group, or every host in a CIDR block
//! ("sweep"). One-shot, or as a repeating beacon. Its listening half, device
//! discovery, is `discovery.rs`; both feed the capture bus, so a beacon and
//! the replies it triggers land on the same Inspector timeline.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use crate::host::Host;
use tokio::net::UdpSocket;

use super::egress;
use super::error::{EngineError, EngineResult};
use super::inspect::{self, Frame, Gate};
use super::jobs::{now_ms, JobInfo, JobRegistry, TaskGuard};
use super::net;
use super::osc_codec::{encode_message, OscArg};
use super::transport::{self, Cause};

/// Guard rail: a sweep never expands past this many hosts.
const MAX_SWEEP_HOSTS: usize = 1024;
/// Guard rail on aggregate send rate (targets × rounds/sec).
const MAX_AGGREGATE_PPS: f64 = 50_000.0;
/// Rounds one wake of a beacon sends at most before it lets the runtime breathe.
const MAX_ROUNDS_PER_WAKE: u64 = 1024;

// ---------------------------------------------------------------------------
// Payload
// ---------------------------------------------------------------------------

/// What to put on the wire. `hex` lets you replay a captured frame verbatim or
/// hand-craft a foreign discovery protocol's magic bytes.
#[derive(Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Payload {
    Osc {
        address: String,
        #[serde(default)]
        args: Vec<OscArg>,
    },
    Text {
        text: String,
    },
    Hex {
        hex: String,
    },
}

impl Payload {
    pub fn encode(&self) -> EngineResult<Vec<u8>> {
        match self {
            Payload::Osc { address, args } => {
                if !address.starts_with('/') {
                    return Err(EngineError::new("node.osc_address").with("value", address));
                }
                Ok(encode_message(address, args))
            }
            Payload::Text { text } => Ok(text.as_bytes().to_vec()),
            Payload::Hex { hex } => parse_hex(hex),
        }
    }

    pub fn summary(&self) -> String {
        match self {
            Payload::Osc { address, args } => {
                if args.is_empty() {
                    address.clone()
                } else {
                    format!(
                        "{address} {}",
                        args.iter()
                            .map(super::osc_codec::arg_str)
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                }
            }
            Payload::Text { text } => text.chars().take(80).collect(),
            Payload::Hex { hex } => format!("hex[{}]", hex.trim()),
        }
    }
}

/// Accepts "de ad be ef", "deadbeef", "0xDE,0xAD" — anything non-hex is ignored.
fn parse_hex(s: &str) -> EngineResult<Vec<u8>> {
    let cleaned: String = s
        .replace("0x", "")
        .replace("0X", "")
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect();
    if cleaned.is_empty() {
        return Err(EngineError::new("hex.empty"));
    }
    if !cleaned.len().is_multiple_of(2) {
        return Err(EngineError::new("hex.invalid").with("value", s.trim()));
    }
    // Only ASCII hex digits are left, so every pair parses.
    Ok((0..cleaned.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&cleaned[i..i + 2], 16).ok())
        .collect())
}

// ---------------------------------------------------------------------------
// Targets
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TargetMode {
    /// `IP:port` or `host:port` destinations, separated by commas, semicolons
    /// or new lines (a space does not separate them).
    List,
    /// A single broadcast address, e.g. `255.255.255.255:9000` or `10.0.0.255:9000`.
    Broadcast,
    /// A multicast group, e.g. `239.1.1.1:9000`.
    Multicast,
    /// Every usable host in a CIDR block, e.g. `192.168.1.0/24` on `port`.
    Sweep,
}

fn is_broadcastish(ip: Ipv4Addr) -> bool {
    ip.is_broadcast() || ip.octets()[3] == 255
}

/// `192.168.1.0/24` → every usable host address on `port`.
fn sweep_hosts(cidr: &str, port: u16) -> EngineResult<Vec<SocketAddr>> {
    if port == 0 {
        return Err(EngineError::new("broadcast.sweep_port"));
    }
    let cidr = cidr.trim();
    let invalid = || EngineError::new("broadcast.cidr_invalid").with("value", cidr);
    let (base, prefix) = cidr.split_once('/').ok_or_else(invalid)?;
    let base: Ipv4Addr = base.trim().parse().map_err(|_| invalid())?;
    let prefix: u32 = match prefix.trim().parse() {
        Ok(prefix) if prefix <= 32 => prefix,
        _ => return Err(EngineError::new("broadcast.prefix_invalid").with("value", prefix.trim())),
    };
    let host_bits = 32 - prefix;
    let count = 1u64 << host_bits;
    if count > MAX_SWEEP_HOSTS as u64 + 2 {
        return Err(EngineError::new("broadcast.sweep_too_large")
            .with("prefix", prefix)
            .with("count", count)
            .with("max", MAX_SWEEP_HOSTS)
            .with("limit", 32 - MAX_SWEEP_HOSTS.ilog2()));
    }

    let net = u32::from(base) & (!0u32).checked_shl(host_bits).unwrap_or(0);
    let mut out = Vec::new();
    // /31 and /32 have no network/broadcast address to skip.
    let (first, last) = if host_bits <= 1 {
        (0, count - 1)
    } else {
        (1, count - 2)
    };
    for i in first..=last {
        let ip = Ipv4Addr::from(net + i as u32);
        out.push(SocketAddr::new(IpAddr::V4(ip), port));
    }
    Ok(out)
}

/// Where one emit goes, every destination checked against the host's
/// `egress` before it is looked up — a sweep's hosts each on their own.
async fn resolve_targets(
    host: &Host,
    mode: TargetMode,
    target: &str,
    port: u16,
) -> EngineResult<Vec<SocketAddr>> {
    let target = target.trim();
    let required = || EngineError::new("broadcast.target_required");
    if target.is_empty() {
        return Err(required());
    }
    // `IP:port`, or `host:port` through DNS so "server.local:9000" works.
    match mode {
        TargetMode::List => {
            let mut out = Vec::new();
            for part in target.split([',', ';', '\n']) {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                out.push(egress::resolve(host, part).await?);
            }
            if out.is_empty() {
                return Err(required());
            }
            Ok(out)
        }
        TargetMode::Broadcast => {
            let addr = egress::resolve(host, target).await?;
            match addr.ip() {
                IpAddr::V4(ip) if is_broadcastish(ip) => Ok(vec![addr]),
                IpAddr::V4(_) => Err(EngineError::new("broadcast.not_broadcast").with("target", target)),
                IpAddr::V6(_) => Err(EngineError::new("broadcast.ipv6")),
            }
        }
        TargetMode::Multicast => {
            let addr = egress::resolve(host, target).await?;
            if !addr.ip().is_multicast() {
                return Err(EngineError::new("broadcast.not_multicast").with("target", target));
            }
            Ok(vec![addr])
        }
        TargetMode::Sweep => {
            let hosts = sweep_hosts(target, port)?;
            for address in &hosts {
                host.egress().address(*address)?;
            }
            Ok(hosts)
        }
    }
}

// ---------------------------------------------------------------------------
// Emitter
// ---------------------------------------------------------------------------

#[derive(Clone, Deserialize)]
pub struct EmitConfig {
    pub mode: TargetMode,
    pub target: String,
    /// Port for `sweep` mode (the other modes carry it in `target`).
    #[serde(default)]
    pub port: u16,
    pub payload: Payload,
    /// Local bind, e.g. "0.0.0.0:0" — pin it to fix the source port or interface.
    #[serde(default)]
    pub bind: Option<String>,
    /// IP TTL / multicast hop limit.
    #[serde(default = "default_ttl")]
    pub ttl: u32,
    /// Loop multicast back to this host (so a local listener sees it).
    #[serde(default = "default_true")]
    pub multicast_loop: bool,
    /// Beacon rounds per second (one round = one packet per target).
    #[serde(default)]
    pub rate: f64,
    /// Stop after this many rounds (0 = unlimited).
    #[serde(default)]
    pub count: u64,
    /// Stop after this long (0 = until stopped).
    #[serde(default)]
    pub duration_s: f64,
}

fn default_ttl() -> u32 {
    1
}
fn default_true() -> bool {
    true
}

#[derive(Clone, Serialize)]
pub struct EmitResult {
    pub targets: usize,
    pub packets: u64,
    pub bytes: u64,
    pub errors: u64,
    /// First few resolved destinations, for the UI to confirm what it hit.
    pub resolved: Vec<String>,
    pub summary: String,
    /// Why the first failed packet failed, for callers that explain it.
    #[serde(skip)]
    pub first_error: Option<(Cause, String)>,
    /// The same, for the interface: the first failure as a code about its target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EngineError>,
}

#[derive(Clone, Serialize)]
struct EmitStat {
    job_id: u64,
    ts: u64,
    /// Destinations each round goes to.
    targets: usize,
    rounds: u64,
    packets: u64,
    bytes: u64,
    errors: u64,
    /// Sends this machine could not make (out of buffers or sockets): not the
    /// network's answer, so not among `errors`. Left out while 0.
    #[serde(skip_serializing_if = "is_zero")]
    local: u64,
    pps: f64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// Build the send socket and apply broadcast / multicast options. Left to
/// choose (no bind, or the screen's `0.0.0.0:0`) it is IPv4, or IPv6 when
/// every target is (an IPv6-only name); a bind that names an interface or a
/// port is used as it is.
async fn emit_socket(host: &Host, cfg: &EmitConfig, targets: &[SocketAddr]) -> EngineResult<UdpSocket> {
    let any = if !targets.is_empty() && targets.iter().all(SocketAddr::is_ipv6) { "[::]:0" } else { "0.0.0.0:0" };
    let named = cfg.bind.as_deref().map(str::trim).filter(|bind| !bind.is_empty() && *bind != "0.0.0.0:0");
    let bind = named.unwrap_or(any);
    let address = super::osc::parse_bind(bind)?;
    // A source the caller names is a port this machine opens; one left to the system is not.
    if named.is_some() {
        host.egress().bind(address)?;
    }
    let sock = UdpSocket::bind(address)
        .await
        .map_err(|e| net::bind_error(bind, e))?;
    let refused = |option: &str, e: std::io::Error| EngineError::new("socket.option_failed").with("option", option).because(e);

    let wants_broadcast = cfg.mode == TargetMode::Broadcast
        || targets.iter().any(|t| match t.ip() {
            IpAddr::V4(ip) => is_broadcastish(ip),
            IpAddr::V6(_) => false,
        });
    if wants_broadcast {
        sock.set_broadcast(true).map_err(|e| refused("SO_BROADCAST", e))?;
    }

    let ttl = cfg.ttl.clamp(1, 255);
    if cfg.mode == TargetMode::Multicast {
        sock.set_multicast_ttl_v4(ttl).map_err(|e| refused("IP_MULTICAST_TTL", e))?;
        sock.set_multicast_loop_v4(cfg.multicast_loop).map_err(|e| refused("IP_MULTICAST_LOOP", e))?;
    } else {
        let _ = sock.set_ttl(ttl);
    }
    Ok(sock)
}

/// Send one packet per target, once. Returns what actually went out.
pub async fn send_once(host: Host, cfg: EmitConfig) -> EngineResult<EmitResult> {
    let targets = resolve_targets(&host, cfg.mode, &cfg.target, cfg.port).await?;
    let bytes = cfg.payload.encode()?;
    let sock = emit_socket(&host, &cfg, &targets).await?;
    let local = sock.local_addr().map(|a| a.to_string()).unwrap_or_default();
    let summary = cfg.payload.summary();
    let capture = inspect::armed(&host);

    let mut packets = 0u64;
    let mut sent_bytes = 0u64;
    let mut errors = 0u64;
    let mut first_error = None;
    let mut error = None;
    for t in &targets {
        match sock.send_to(&bytes, t).await {
            Ok(n) => {
                packets += 1;
                sent_bytes += n as u64;
                if capture {
                    inspect::publish(
                        &host,
                        Frame::tx(proto_of(&cfg.payload), "broadcast")
                            .local(&local)
                            .remote(t)
                            .payload(&bytes)
                            .summary(summary.clone())
                            .verdict(mode_label(cfg.mode)),
                    );
                }
            }
            Err(e) => {
                errors += 1;
                if first_error.is_none() {
                    first_error = Some((transport::of_io(&e), format!("{t}: {e}")));
                    error = Some(transport::of_io(&e).error(&t.to_string()).because(&e));
                }
                if capture {
                    inspect::publish(
                        &host,
                        Frame::tx(proto_of(&cfg.payload), "broadcast")
                            .local(&local)
                            .remote(t)
                            .size(bytes.len())
                            .summary(summary.clone())
                            .verdict(format!("error: {e}")),
                    );
                }
            }
        }
    }

    Ok(EmitResult {
        targets: targets.len(),
        packets,
        bytes: sent_bytes,
        errors,
        resolved: targets.iter().take(8).map(|a| a.to_string()).collect(),
        summary,
        first_error,
        error,
    })
}

fn proto_of(p: &Payload) -> &'static str {
    match p {
        Payload::Osc { .. } => "osc",
        _ => "udp",
    }
}

/// The mode as the interface writes it, for `job.beacon`'s parameters.
fn mode_name(m: TargetMode) -> &'static str {
    match m {
        TargetMode::List => "list",
        TargetMode::Broadcast => "broadcast",
        TargetMode::Multicast => "multicast",
        TargetMode::Sweep => "sweep",
    }
}

fn mode_label(m: TargetMode) -> &'static str {
    match m {
        TargetMode::List => "fan-out",
        TargetMode::Broadcast => "broadcast",
        TargetMode::Multicast => "multicast",
        TargetMode::Sweep => "sweep",
    }
}

/// Repeat the emit on an interval as a stoppable job.
pub async fn start_beacon(
    host: Host,
    jobs: JobRegistry,
    cfg: EmitConfig,
) -> EngineResult<JobInfo> {
    let targets = resolve_targets(&host, cfg.mode, &cfg.target, cfg.port).await?;
    let payload = cfg.payload.encode()?;
    let rate = cfg.rate;
    // Finite and above 0, with a period a clock can hold and tick on: a rate so
    // small its interval overflows `Duration`, or so large (or infinite) the
    // interval rounds to zero, would panic the ticker instead of running.
    let rate_ok = rate.is_finite()
        && rate > 0.0
        && Duration::try_from_secs_f64(1.0 / rate).is_ok_and(|period| !period.is_zero());
    if !rate_ok {
        return Err(EngineError::new("broadcast.rate_invalid"));
    }
    let aggregate = rate * targets.len() as f64;
    if aggregate > MAX_AGGREGATE_PPS {
        return Err(EngineError::new("broadcast.rate_limit")
            .with("pps", format!("{aggregate:.0}"))
            .with("targets", targets.len())
            .with("max", MAX_AGGREGATE_PPS));
    }

    let sock = emit_socket(&host, &cfg, &targets).await?;
    let local = sock.local_addr().map(|a| a.to_string()).unwrap_or_default();
    let summary = cfg.payload.summary();
    let proto = proto_of(&cfg.payload);
    let verdict = mode_label(cfg.mode);

    let id = jobs.next_id();
    let info = JobInfo::new(id, "beacon", format!("Beacon {} → {} ×{} @{}/s", verdict, cfg.target, targets.len(), rate))
        .with("mode", mode_name(cfg.mode))
        .with("target", &cfg.target)
        .with("targets", targets.len())
        .with("rate", rate);

    let host_cl = host.clone();
    let jobs_cl = jobs.clone();
    let handle = tokio::spawn(async move {
        let packets = Arc::new(AtomicU64::new(0));
        let bytes = Arc::new(AtomicU64::new(0));
        let errors = Arc::new(AtomicU64::new(0));
        let local_failures = Arc::new(AtomicU64::new(0));
        let rounds = Arc::new(AtomicU64::new(0));
        let gate = Gate::new(50);
        // Stopping the beacon must stop its reporter; the guard aborts it when
        // this task's future is dropped on cancel.
        let mut guard = TaskGuard::new();

        let reporter = {
            let (host_r, p, b, e, l, r, fanout) = (
                host_cl.clone(),
                packets.clone(),
                bytes.clone(),
                errors.clone(),
                local_failures.clone(),
                rounds.clone(),
                targets.len(),
            );
            tokio::spawn(async move {
                let mut prev = 0u64;
                loop {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    let now = p.load(Ordering::Relaxed);
                    let pps = (now - prev) as f64 * 4.0;
                    prev = now;
                    host_r.emit(
                        "broadcast://emit-stat",
                        EmitStat {
                            job_id: id,
                            ts: now_ms(),
                            targets: fanout,
                            rounds: r.load(Ordering::Relaxed),
                            packets: now,
                            bytes: b.load(Ordering::Relaxed),
                            errors: e.load(Ordering::Relaxed),
                            local: l.load(Ordering::Relaxed),
                            pps,
                        },
                    );
                }
            })
        };

        // Round n is due at n / rate from the start, and each wake sends every
        // round due by then. An interval that skips missed ticks sent one
        // round per timer tick instead — on a Windows timer of 15.6 ms, 64 a
        // second whatever the rate asked.
        let start = std::time::Instant::now();
        let ends = (cfg.duration_s > 0.0).then(|| Duration::from_secs_f64(cfg.duration_s));
        let mut error: Option<EngineError> = None;
        let mut done: u64 = 0;

        'beacon: loop {
            let due = (start.elapsed().as_secs_f64() * rate) as u64 + 1;
            // Far behind (a machine that stalled): what more than a second late
            // would have gone out is not sent in one burst now.
            done = done.max(due.saturating_sub((rate as u64).max(1)));
            let mut this_wake = 0;
            while done < due && this_wake < MAX_ROUNDS_PER_WAKE {
                if ends.is_some_and(|ends| start.elapsed() >= ends) {
                    break 'beacon;
                }
                // Check before counting, so the reported round total matches what
                // actually went out.
                if cfg.count > 0 && rounds.load(Ordering::Relaxed) >= cfg.count {
                    break 'beacon;
                }
                done += 1;
                this_wake += 1;
                rounds.fetch_add(1, Ordering::Relaxed);
                // Sample the capture: a fast beacon must not flood the Inspector.
                // A round not drawn is a frame per target not shown.
                let capture = inspect::armed(&host_cl) && gate.allow_for(targets.len() as u64);
                for t in &targets {
                    match sock.send_to(&payload, t).await {
                        Ok(n) => {
                            packets.fetch_add(1, Ordering::Relaxed);
                            bytes.fetch_add(n as u64, Ordering::Relaxed);
                            if capture {
                                let frame = Frame::tx(proto, "beacon")
                                    .job(id)
                                    .local(&local)
                                    .remote(t)
                                    .payload(&payload)
                                    .summary(summary.clone())
                                    .verdict(verdict);
                                // The round's first frame says what the gate held back.
                                inspect::publish(&host_cl, gate.mark(frame));
                            }
                        }
                        Err(e) => {
                            // Out of buffers at a high rate is this machine's limit,
                            // not the network refusing: counted apart.
                            if transport::out_of_resources(&e) {
                                local_failures.fetch_add(1, Ordering::Relaxed);
                            } else {
                                errors.fetch_add(1, Ordering::Relaxed);
                            }
                            // A persistent send error (no route, blocked broadcast)
                            // would otherwise spin silently.
                            if errors.load(Ordering::Relaxed) + local_failures.load(Ordering::Relaxed) > 32 && packets.load(Ordering::Relaxed) == 0
                            {
                                error = Some(transport::of_io(&e).error(&t.to_string()).because(e));
                            }
                        }
                    }
                }
                if error.is_some() {
                    break 'beacon;
                }
            }
            // Until the next round is due, or the beacon's end if that comes first.
            let mut next = Duration::from_secs_f64(done as f64 / rate);
            if let Some(ends) = ends {
                next = next.min(ends);
            }
            match next.checked_sub(start.elapsed()) {
                Some(wait) if !wait.is_zero() => tokio::time::sleep(wait).await,
                _ => tokio::task::yield_now().await,
            }
            if ends.is_some_and(|ends| start.elapsed() >= ends) {
                break;
            }
        }

        guard.watch(reporter.abort_handle());
        drop(guard);
        // Same reason as the storm reporter: a beacon that runs out its own
        // count or duration has to leave the real totals on screen, not the
        // last 250 ms tick.
        host_cl.emit(
            "broadcast://emit-stat",
            EmitStat {
                job_id: id,
                ts: now_ms(),
                targets: targets.len(),
                rounds: rounds.load(Ordering::Relaxed),
                packets: packets.load(Ordering::Relaxed),
                bytes: bytes.load(Ordering::Relaxed),
                errors: errors.load(Ordering::Relaxed),
                local: local_failures.load(Ordering::Relaxed),
                pps: 0.0,
            },
        );
        host_cl.emit(
            "job://ended",
            serde_json::json!({ "job_id": id, "kind": "beacon", "error": error }),
        );
        jobs_cl.finish(id);
    });

    jobs.insert(info.clone(), handle);
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::bind_udp;
    use crate::inspect::describe_payload;

    #[test]
    fn parses_hex_in_several_notations() {
        assert_eq!(parse_hex("de ad be ef").unwrap(), vec![0xde, 0xad, 0xbe, 0xef]);
        assert_eq!(parse_hex("DEADBEEF").unwrap(), vec![0xde, 0xad, 0xbe, 0xef]);
        assert_eq!(parse_hex("0xDE,0xAD").unwrap(), vec![0xde, 0xad]);
        let odd = parse_hex(" abc ").unwrap_err();
        assert_eq!((odd.code.as_str(), odd.params["value"].as_str()), ("hex.invalid", "abc"));
        assert!(parse_hex("").unwrap_err().is("hex.empty"));
        assert!(parse_hex("zz").unwrap_err().is("hex.empty"), "nothing hex is left");
    }

    #[test]
    fn sweep_skips_network_and_broadcast() {
        let hosts = sweep_hosts("192.168.1.0/29", 9000).unwrap();
        assert_eq!(hosts.len(), 6);
        assert_eq!(hosts[0].to_string(), "192.168.1.1:9000");
        assert_eq!(hosts[5].to_string(), "192.168.1.6:9000");
    }

    #[test]
    fn sweep_honours_the_host_cap() {
        let wide = sweep_hosts("10.0.0.0/8", 9000).unwrap_err();
        assert_eq!(wide.code, "broadcast.sweep_too_large");
        let params: Vec<(&str, &str)> = wide.params.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
        assert_eq!(params, [("count", "16777216"), ("limit", "22"), ("max", "1024"), ("prefix", "8")]);
        assert_eq!(sweep_hosts("10.0.0.0/22", 9000).unwrap().len(), 1022, "the limit it names is accepted");
        assert!(sweep_hosts("10.0.0.0/24", 9000).is_ok());
    }

    #[test]
    fn sweep_says_which_part_of_the_block_is_wrong() {
        for (cidr, port, code, value) in [
            ("10.0.0.0/24", 0, "broadcast.sweep_port", None),
            ("10.0.0.0", 9000, "broadcast.cidr_invalid", Some("10.0.0.0")),
            (" 10.0.0/24 ", 9000, "broadcast.cidr_invalid", Some("10.0.0/24")),
            ("server.local/24", 9000, "broadcast.cidr_invalid", Some("server.local/24")),
            ("10.0.0.0/33", 9000, "broadcast.prefix_invalid", Some("33")),
            ("10.0.0.0/x", 9000, "broadcast.prefix_invalid", Some("x")),
        ] {
            let error = sweep_hosts(cidr, port).unwrap_err();
            assert_eq!((error.code.as_str(), error.params.get("value").map(String::as_str)), (code, value), "{cidr}");
        }
    }

    #[test]
    fn sweep_normalizes_a_non_network_base() {
        let hosts = sweep_hosts("192.168.1.77/30", 9000).unwrap();
        assert_eq!(hosts.len(), 2);
        assert_eq!(hosts[0].to_string(), "192.168.1.77:9000");
    }

    #[test]
    fn broadcast_addresses_are_recognized() {
        assert!(is_broadcastish("255.255.255.255".parse().unwrap()));
        assert!(is_broadcastish("192.168.1.255".parse().unwrap()));
        assert!(!is_broadcastish("192.168.1.10".parse().unwrap()));
    }

    #[test]
    fn describes_osc_and_opaque_payloads() {
        let osc = encode_message("/ping", &[OscArg::Int(1)]);
        let (proto, summary, detail) = describe_payload(&osc);
        assert_eq!(proto, "osc");
        assert!(summary.starts_with("/ping"));
        assert!(detail.is_some());

        let (proto, summary, _) = describe_payload(b"HELLO-PROBE");
        assert_eq!(proto, "udp");
        assert_eq!(summary, "HELLO-PROBE");
    }

    /// A config with the knobs a test doesn't care about set to their defaults.
    fn cfg_for(mode: TargetMode, target: &str, payload: Payload) -> EmitConfig {
        EmitConfig {
            mode,
            target: target.to_string(),
            port: 0,
            payload,
            bind: None,
            ttl: 1,
            multicast_loop: true,
            rate: 0.0,
            count: 0,
            duration_s: 0.0,
        }
    }

    #[tokio::test]
    async fn emits_to_a_resolved_target_and_the_listener_decodes_it() {
        let rx = bind_udp("127.0.0.1:0".parse().unwrap(), true).unwrap();
        let port = rx.local_addr().unwrap().port();

        let cfg = cfg_for(
            TargetMode::List,
            &format!("127.0.0.1:{port}"),
            Payload::Osc {
                address: "/hello/discover".into(),
                args: vec![OscArg::Str("who".into())],
            },
        );
        let host = Host::new(crate::host::Recorder::new(), crate::inspect::Capture::new());
        let targets = resolve_targets(&host, cfg.mode, &cfg.target, cfg.port).await.unwrap();
        assert_eq!(targets.len(), 1);

        let sock = emit_socket(&host, &cfg, &targets).await.unwrap();
        let bytes = cfg.payload.encode().unwrap();
        sock.send_to(&bytes, targets[0]).await.unwrap();

        let mut buf = vec![0u8; 2048];
        let (n, _) = tokio::time::timeout(Duration::from_secs(2), rx.recv_from(&mut buf))
            .await
            .expect("no packet arrived within 2s")
            .unwrap();

        let (proto, summary, _) = describe_payload(&buf[..n]);
        assert_eq!(proto, "osc");
        assert_eq!(summary, "/hello/discover \"who\"");
    }

    #[tokio::test]
    async fn a_host_name_reaches_an_ipv4_listener_and_an_ipv6_target_gets_an_ipv6_socket() {
        let host = Host::new(crate::host::Recorder::new(), crate::inspect::Capture::new());
        let device = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let target = format!("localhost:{}", device.local_addr().unwrap().port());
        // `localhost` may list ::1 first; the device listens on IPv4 only.
        let sent = send_once(host.clone(), cfg_for(TargetMode::List, &target, Payload::Text { text: "hello".into() })).await.unwrap();
        assert_eq!((sent.packets, sent.errors), (1, 0), "{:?}", sent.first_error);
        let mut buf = [0u8; 16];
        let (n, _) = tokio::time::timeout(Duration::from_secs(2), device.recv_from(&mut buf)).await.expect("it arrived").unwrap();
        assert_eq!(&buf[..n], b"hello");

        let v6 = cfg_for(TargetMode::List, "[::1]:9", Payload::Text { text: "x".into() });
        let targets = resolve_targets(&host, v6.mode, &v6.target, 0).await.unwrap();
        assert!(emit_socket(&host, &v6, &targets).await.unwrap().local_addr().unwrap().is_ipv6());
        let screen = EmitConfig { bind: Some("0.0.0.0:0".into()), ..v6 };
        assert!(emit_socket(&host, &screen, &targets).await.unwrap().local_addr().unwrap().is_ipv6(), "the screen's own default leaves the family to the targets");
        let mixed = cfg_for(TargetMode::List, "[::1]:9, 127.0.0.1:9", Payload::Text { text: "x".into() });
        let targets = resolve_targets(&host, mixed.mode, &mixed.target, 0).await.unwrap();
        assert!(emit_socket(&host, &mixed, &targets).await.unwrap().local_addr().unwrap().is_ipv4());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_beacon_reports_its_targets() {
        let recorder = crate::host::Recorder::new();
        let host = Host::new(recorder.clone(), crate::inspect::Capture::new());
        let jobs = JobRegistry::new();
        let (a, b) = (UdpSocket::bind("127.0.0.1:0").await.unwrap(), UdpSocket::bind("127.0.0.1:0").await.unwrap());
        let list = format!("{};{}", a.local_addr().unwrap(), b.local_addr().unwrap());
        let cfg = EmitConfig { rate: 20.0, count: 2, ..cfg_for(TargetMode::List, &list, Payload::Text { text: "x".into() }) };
        start_beacon(host, jobs, cfg).await.unwrap();
        let ended = recorder.clone();
        tokio::task::spawn_blocking(move || ended.wait_for("job://ended", Duration::from_secs(5), |_| true)).await.unwrap().expect("two rounds and done");
        let stats = recorder.payloads("broadcast://emit-stat");
        assert!(stats.iter().all(|stat| stat["targets"] == 2), "every report names the targets: {stats:?}");
        assert!(stats.iter().any(|stat| stat["rounds"] == 2 && stat["packets"] == 4), "{stats:?}");
    }

    #[tokio::test]
    async fn broadcast_mode_turns_on_so_broadcast() {
        let cfg = cfg_for(
            TargetMode::Broadcast,
            "255.255.255.255:9999",
            Payload::Text { text: "probe".into() },
        );
        let host = Host::new(crate::host::Recorder::new(), crate::inspect::Capture::new());
        let targets = resolve_targets(&host, cfg.mode, &cfg.target, cfg.port).await.unwrap();
        let sock = emit_socket(&host, &cfg, &targets).await.unwrap();
        assert!(sock.broadcast().unwrap());
    }

    #[tokio::test]
    async fn modes_reject_addresses_of_the_wrong_shape() {
        let host = Host::new(crate::host::Recorder::new(), crate::inspect::Capture::new());
        let refused = |mode, target: &'static str| {
            let host = host.clone();
            async move { resolve_targets(&host, mode, target, 0).await.err().map(EngineError::into_code) }
        };
        // A plain host is not a broadcast address…
        assert_eq!(refused(TargetMode::Broadcast, "192.168.1.10:9000").await.as_deref(), Some("broadcast.not_broadcast"));
        assert_eq!(refused(TargetMode::Broadcast, "[ff02::1]:9000").await.as_deref(), Some("broadcast.ipv6"));
        // …and 239.x is a group, not a unicast host, so multicast accepts it.
        assert_eq!(refused(TargetMode::Multicast, "239.1.1.1:9000").await, None);
        assert_eq!(refused(TargetMode::Multicast, "192.168.1.10:9000").await.as_deref(), Some("broadcast.not_multicast"));
        assert_eq!(refused(TargetMode::List, "").await.as_deref(), Some("broadcast.target_required"));
        assert_eq!(refused(TargetMode::List, " , ;").await.as_deref(), Some("broadcast.target_required"));
        // A target without a port, or a name that does not resolve, says so.
        assert_eq!(refused(TargetMode::List, "127.0.0.1").await.as_deref(), Some("transport.target_invalid"));
        assert_eq!(refused(TargetMode::List, "no-such-host.invalid:9000").await.as_deref(), Some("transport.dns"));
    }

    #[tokio::test]
    async fn a_beacon_refuses_settings_that_cannot_work() {
        let host = Host::new(crate::host::Recorder::new(), crate::inspect::Capture::new());
        let jobs = JobRegistry::new();
        let mut cfg = cfg_for(TargetMode::List, "127.0.0.1:9", Payload::Text { text: "x".into() });
        assert!(start_beacon(host.clone(), jobs.clone(), cfg.clone()).await.unwrap_err().is("broadcast.rate_invalid"));
        cfg.rate = 60_000.0;
        let limit = start_beacon(host.clone(), jobs.clone(), cfg.clone()).await.unwrap_err();
        assert_eq!((limit.code.as_str(), limit.params["pps"].as_str(), limit.params["targets"].as_str()), ("broadcast.rate_limit", "60000", "1"));
        cfg.rate = 1.0;
        cfg.bind = Some("0.0.0.0".into());
        assert!(start_beacon(host.clone(), jobs.clone(), cfg).await.unwrap_err().is("node.bind_invalid"));
    }

    #[test]
    fn payload_encodes_each_kind() {
        let osc = Payload::Osc {
            address: "/probe".into(),
            args: vec![OscArg::Str("who".into())],
        };
        assert!(!osc.encode().unwrap().is_empty());
        assert_eq!(osc.summary(), "/probe \"who\"");

        let bad = Payload::Osc {
            address: "probe".into(),
            args: vec![],
        };
        let error = bad.encode().unwrap_err();
        assert_eq!((error.code.as_str(), error.params["value"].as_str()), ("node.osc_address", "probe"));

        let text = Payload::Text {
            text: "HELLO?".into(),
        };
        assert_eq!(text.encode().unwrap(), b"HELLO?".to_vec());
    }
}
