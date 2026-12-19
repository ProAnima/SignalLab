//! Where a call may reach: the hosts and ports a person allowed, so that an
//! assistant driving Signal Lab (`signallab mcp --allow`) reaches those and
//! nothing else, whatever address the model names.
//!
//! An [`Egress`] rides on the [`Host`] a command runs with (`Host::within`),
//! so every module that sends or listens already holds it: a destination is
//! checked before it is looked up (`resolve`, `Egress::target`), every HTTP
//! request and every redirect it follows before it goes (`Egress::url`), a
//! port before it is opened (`Egress::bind`). A run, its emulators, relays,
//! listeners and connections all hold the run's host, so they keep to the same
//! list. Without a list (`Egress::any`, the app, the server's pages, the
//! command line) nothing changes.
//!
//! A rule is matched against the address as the traffic names it, not
//! against what DNS answers for it: a name is allowed only by a name rule, an
//! address only by an address rule. So a lookup never decides what is
//! reached — redirects, a name that resolves elsewhere tomorrow, a name that
//! carries data out in the lookup itself — and anything a rule does not
//! clearly cover is refused (`127.1` is a name, not `127.0.0.1`).

use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use crate::error::{EngineError, EngineResult};
use crate::host::Host;
use crate::transport;

/// The rules that allow this machine's own loopback: what `signallab mcp`
/// allows when it is given no `--allow`, and adds to what it is given.
pub const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.0/8", "::1"];

/// The word that lifts the limit, said on purpose: `--allow any`.
pub const ANY: &str = "any";

/// What a rule names.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Scope {
    /// One DNS name, exactly.
    Name(String),
    /// Every name under a domain: `*.lab.example` holds `a.lab.example`, not `lab.example`.
    Under(String),
    /// An address range; one address is a range of one.
    Net { base: IpAddr, prefix: u8 },
}

/// One allowed host, with its port when the rule names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    scope: Scope,
    port: Option<u16>,
}

/// A host as traffic names it: an address, or a name.
#[derive(Debug, PartialEq, Eq)]
enum Named {
    Address(IpAddr),
    Name(String),
}

impl Named {
    /// `host` as written in a target or a URL: brackets, a zone and one
    /// trailing dot taken off; an address when it reads as one exactly.
    fn of(host: &str) -> Named {
        let host = host.trim();
        let host = host.strip_prefix('[').and_then(|inner| inner.strip_suffix(']')).unwrap_or(host);
        let host = host.strip_suffix('.').unwrap_or(host);
        let address = host.split('%').next().unwrap_or(host);
        match address.parse::<IpAddr>() {
            Ok(ip) => Named::Address(ip.to_canonical()),
            Err(_) => Named::Name(host.to_ascii_lowercase()),
        }
    }
}

/// The addresses a call may reach. Cheap to clone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Egress {
    /// `None`: no limit.
    rules: Option<Arc<[Rule]>>,
}

impl Egress {
    /// No limit: the app, the server's pages, the command line.
    pub fn any() -> Self {
        Egress { rules: None }
    }

    /// Only what `rules` allow (`host`, `host:port`, `*.domain`, an address,
    /// a range); [`ANY`] among them lifts the limit. An empty list allows
    /// nothing at all.
    pub fn only<S: AsRef<str>>(rules: &[S]) -> EngineResult<Self> {
        let mut parsed = Vec::new();
        for text in rules {
            let text = text.as_ref().trim();
            if text.eq_ignore_ascii_case(ANY) {
                return Ok(Egress::any());
            }
            let rule = Rule::parse(text)?;
            if !parsed.contains(&rule) {
                parsed.push(rule);
            }
        }
        Ok(Egress { rules: Some(parsed.into()) })
    }

    /// Whether anything is out of reach.
    pub fn is_limited(&self) -> bool {
        self.rules.is_some()
    }

    /// The rules as they read, normalized: what goes to a server with each call.
    /// `None` when there is no limit.
    pub fn rules(&self) -> Option<Vec<String>> {
        self.rules.as_ref().map(|rules| rules.iter().map(Rule::to_string).collect())
    }

    fn allows(&self, host: &Named, port: u16) -> bool {
        match &self.rules {
            None => true,
            Some(rules) => rules.iter().any(|rule| rule.holds(host, port)),
        }
    }

    /// `host` on `port`, before anything is looked up or sent.
    pub fn host_port(&self, host: &str, port: u16) -> EngineResult<()> {
        if self.allows(&Named::of(host), port) {
            Ok(())
        } else {
            Err(EngineError::new("egress.refused").with("target", shown(host, port)))
        }
    }

    /// A destination as a target field writes it — `IP:port`, `[v6]:port`,
    /// `host:port` — before it is looked up. Anything that is not a target is
    /// left for the lookup to refuse: `transport::resolve` looks up only
    /// what this splits the same way.
    pub fn target(&self, spec: &str) -> EngineResult<()> {
        if !self.is_limited() {
            return Ok(());
        }
        let spec = spec.trim();
        if let Ok(address) = spec.parse::<SocketAddr>() {
            return self.address(address);
        }
        match spec.rsplit_once(':') {
            Some((host, port)) => match port.parse::<u16>() {
                Ok(port) => self.host_port(host, port),
                Err(_) => Ok(()),
            },
            None => Ok(()),
        }
    }

    /// An address already looked up, or given as one: a sweep's hosts, a reply's address.
    pub fn address(&self, address: SocketAddr) -> EngineResult<()> {
        self.host_port(&address.ip().to_string(), address.port())
    }

    /// An HTTP or WebSocket URL: its host and port (the scheme's when none is
    /// written), as the client will connect to them.
    pub fn url(&self, url: &reqwest::Url) -> EngineResult<()> {
        if !self.is_limited() {
            return Ok(());
        }
        match (url.host_str(), url.port_or_known_default()) {
            (Some(host), Some(port)) => self.host_port(host, port),
            _ => Err(EngineError::new("egress.refused").with("target", url.origin().ascii_serialization())),
        }
    }

    /// A redirect's next URL. Refused, it names only the place, never the path
    /// and query the other side put in it.
    pub fn redirect(&self, url: &reqwest::Url) -> EngineResult<()> {
        self.url(url).map_err(|_| EngineError::new("egress.redirect_refused").with("url", url.origin().ascii_serialization()))
    }

    /// A port this machine opens to listen or answer on. Only address rules
    /// hold a bind: every interface (`0.0.0.0`, `::`) takes a rule that names
    /// it, and a port the system picks (`:0`) a rule without a port.
    pub fn bind(&self, address: SocketAddr) -> EngineResult<()> {
        if self.allows(&Named::Address(address.ip().to_canonical()), address.port()) {
            Ok(())
        } else {
            Err(EngineError::new("egress.bind_refused").with("bind", address))
        }
    }
}

/// `host:port` as the refusal shows it, an IPv6 address in brackets.
fn shown(host: &str, port: u16) -> String {
    let host = host.trim();
    let host = host.strip_prefix('[').and_then(|inner| inner.strip_suffix(']')).unwrap_or(host);
    if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
}

/// The address `spec` names, looked up only when the call may reach it: the
/// one way a destination becomes an address in the engine.
pub async fn resolve(host: &Host, spec: &str) -> EngineResult<SocketAddr> {
    host.egress().target(spec)?;
    transport::resolve(spec).await
}

// ---- rules ----------------------------------------------------------------

fn invalid(text: &str) -> EngineError {
    EngineError::new("egress.rule_invalid").with("rule", text)
}

/// An address or a range: `10.0.0.1`, `10.0.0.0/24`, `::1`, `fd00::/8`.
/// `None` when it does not start with an address; a bad prefix is `Err`.
fn net(text: &str) -> Option<Result<Scope, ()>> {
    let (address, prefix) = match text.split_once('/') {
        Some((address, prefix)) => (address, Some(prefix)),
        None => (text, None),
    };
    let base = address.parse::<IpAddr>().ok()?;
    match prefix {
        // One address: an IPv4 one written as IPv6 (`::ffff:10.0.0.1`) is that IPv4 one.
        None => {
            let base = base.to_canonical();
            Some(Ok(Scope::Net { base, prefix: if base.is_ipv4() { 32 } else { 128 } }))
        }
        Some(prefix) => match prefix.parse::<u8>() {
            Ok(prefix) if prefix <= if base.is_ipv4() { 32 } else { 128 } => Some(Ok(Scope::Net { base: masked(base, prefix), prefix })),
            _ => Some(Err(())),
        },
    }
}

/// `address` with the bits past `prefix` cleared.
fn masked(address: IpAddr, prefix: u8) -> IpAddr {
    match address {
        IpAddr::V4(ip) => IpAddr::V4((u32::from(ip) & mask32(prefix)).into()),
        IpAddr::V6(ip) => IpAddr::V6((u128::from(ip) & mask128(prefix)).into()),
    }
}

fn mask32(prefix: u8) -> u32 {
    if prefix == 0 { 0 } else { u32::MAX << (32 - u32::from(prefix.min(32))) }
}

fn mask128(prefix: u8) -> u128 {
    if prefix == 0 { 0 } else { u128::MAX << (128 - u32::from(prefix.min(128))) }
}

/// A DNS name as rules write it: labels of letters, digits, `-` and `_`.
fn name(text: &str) -> Option<String> {
    let text = text.strip_suffix('.').unwrap_or(text).to_ascii_lowercase();
    let fits = !text.is_empty()
        && text.len() <= 253
        && text.split('.').all(|label| !label.is_empty() && label.len() <= 63 && label.chars().all(|char| char.is_ascii_alphanumeric() || char == '-' || char == '_'));
    fits.then_some(text)
}

fn port(text: &str) -> Option<u16> {
    text.parse::<u16>().ok().filter(|port| *port != 0)
}

impl Rule {
    /// `host`, `host:port`, `*.domain[:port]`, `IP`, `IP:port`, `[v6]:port`,
    /// a range `10.0.0.0/24[:port]` or `[fd00::/8]:port`.
    pub fn parse(text: &str) -> EngineResult<Rule> {
        let text = text.trim();
        if text.is_empty() {
            return Err(invalid(text));
        }
        let host_rule = |host: &str, port: Option<u16>| -> EngineResult<Rule> {
            if let Some(scope) = net(host) {
                return scope.map(|scope| Rule { scope, port }).map_err(|_| invalid(text));
            }
            match host.strip_prefix("*.") {
                Some(domain) => name(domain).map(|domain| Rule { scope: Scope::Under(domain), port }).ok_or_else(|| invalid(text)),
                None => name(host).map(|host| Rule { scope: Scope::Name(host), port }).ok_or_else(|| invalid(text)),
            }
        };
        // `[v6]`, `[v6]:port`, `[v6/len]:port`: only addresses go in brackets.
        if let Some(rest) = text.strip_prefix('[') {
            let (inside, after) = rest.split_once(']').ok_or_else(|| invalid(text))?;
            let port = match after {
                "" => None,
                _ => Some(after.strip_prefix(':').and_then(port).ok_or_else(|| invalid(text))?),
            };
            return match net(inside) {
                Some(Ok(scope @ Scope::Net { base: IpAddr::V6(_), .. })) => Ok(Rule { scope, port }),
                _ => Err(invalid(text)),
            };
        }
        // An IPv6 address or range without brackets (two colons or more) has no port.
        if text.matches(':').count() >= 2 {
            return match net(text) {
                Some(Ok(scope)) => Ok(Rule { scope, port: None }),
                _ => Err(invalid(text)),
            };
        }
        match text.rsplit_once(':') {
            Some((host, given)) => host_rule(host, Some(port(given).ok_or_else(|| invalid(text))?)),
            None => host_rule(text, None),
        }
    }

    fn holds(&self, host: &Named, port: u16) -> bool {
        if self.port.is_some_and(|allowed| allowed != port) {
            return false;
        }
        match (&self.scope, host) {
            (Scope::Name(allowed), Named::Name(name)) => allowed == name,
            (Scope::Under(domain), Named::Name(name)) => name.len() > domain.len() + 1 && name.ends_with(domain.as_str()) && name.as_bytes()[name.len() - domain.len() - 1] == b'.',
            (Scope::Net { base, prefix }, Named::Address(address)) => match (base, address) {
                (IpAddr::V4(base), IpAddr::V4(address)) => u32::from(*address) & mask32(*prefix) == u32::from(*base),
                (IpAddr::V6(base), IpAddr::V6(address)) => u128::from(*address) & mask128(*prefix) == u128::from(*base),
                _ => false,
            },
            _ => false,
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let host = match &self.scope {
            Scope::Name(name) => name.clone(),
            Scope::Under(domain) => format!("*.{domain}"),
            Scope::Net { base, prefix } => {
                let whole = if base.is_ipv4() { 32 } else { 128 };
                if *prefix == whole { base.to_string() } else { format!("{base}/{prefix}") }
            }
        };
        match self.port {
            Some(port) if host.contains(':') => write!(f, "[{host}]:{port}"),
            Some(port) => write!(f, "{host}:{port}"),
            None => f.write_str(&host),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only(rules: &[&str]) -> Egress {
        Egress::only(rules).unwrap()
    }

    fn refused(result: EngineResult<()>) -> String {
        result.unwrap_err().into_code()
    }

    #[test]
    fn rules_read_as_people_write_them() {
        let read = |text: &str| Rule::parse(text).map(|rule| rule.to_string()).map_err(EngineError::into_code);
        for (text, normal) in [
            ("localhost", "localhost"),
            ("Device.LAB.", "device.lab"),
            ("device.lab:8080", "device.lab:8080"),
            ("*.lab.example", "*.lab.example"),
            ("*.Lab.Example:443", "*.lab.example:443"),
            ("192.168.1.20", "192.168.1.20"),
            ("192.168.1.20:9000", "192.168.1.20:9000"),
            ("10.0.0.0/24", "10.0.0.0/24"),
            ("10.0.0.7/24", "10.0.0.0/24"),
            ("10.0.0.0/24:80", "10.0.0.0/24:80"),
            ("::1", "::1"),
            ("fd00::/8", "fd00::/8"),
            ("[::1]:9000", "[::1]:9000"),
            ("[fd00::/8]:80", "[fd00::/8]:80"),
            ("::ffff:10.0.0.1", "10.0.0.1"),
            ("0.0.0.0", "0.0.0.0"),
            ("0.0.0.0/0", "0.0.0.0/0"),
        ] {
            assert_eq!(read(text), Ok(normal.to_string()), "{text}");
        }
        for text in ["", " ", "host:0", "host:65536", "host:http", "10.0.0.0/33", "fd00::/129", "*", "*.", "a.*.b", "bad host", "[::1", "[10.0.0.1]:80", "fd00::1:80:x", "-.-.:x", "exa mple.com"] {
            assert_eq!(read(text), Err("egress.rule_invalid".into()), "{text:?}");
        }
        assert!(!Egress::only(&["any"]).unwrap().is_limited());
        assert!(!Egress::only(&["10.0.0.1", "ANY"]).unwrap().is_limited());
        assert_eq!(only(&["a.lab", "A.LAB"]).rules(), Some(vec!["a.lab".to_string()]), "the same rule once");
        assert_eq!(Egress::any().rules(), None);
    }

    #[test]
    fn a_name_is_allowed_by_name_and_an_address_by_address() {
        let egress = only(&["device.lab", "*.studio.example:443", "192.168.1.0/24", "[fd00::/8]:80", "10.9.9.9:9000"]);
        for target in ["device.lab:80", "DEVICE.lab.:9000", "cam.studio.example:443", "a.b.studio.example:443", "192.168.1.20:7000", "[fd00::1]:80", "10.9.9.9:9000", "[::ffff:192.168.1.5]:1"] {
            assert_eq!(egress.target(target), Ok(()), "{target}");
        }
        for target in ["evil.example:80", "studio.example:443", "cam.studio.example:80", "xstudio.example:443", "192.168.2.1:80", "[fd00::1]:81", "10.9.9.9:9001", "[fe80::1]:80"] {
            assert_eq!(refused(egress.target(target)), "egress.refused", "{target}");
        }
        // What a lookup would make of a name is never asked: these are names, and no rule names them.
        for target in ["127.1:80", "2130706433:80", "0x7f.0.0.1:80", "192.168.1.20.nip.io:80", "localhost:80"] {
            assert_eq!(refused(egress.target(target)), "egress.refused", "{target}");
        }
        let error = egress.target("evil.example:8080").unwrap_err();
        assert_eq!(error.params["target"], "evil.example:8080");
        assert_eq!(egress.host_port("fd00::2", 81).unwrap_err().params["target"], "[fd00::2]:81");
        // Not a target at all: the lookup refuses it, without looking anything up.
        assert_eq!(egress.target("nonsense"), Ok(()));
        assert_eq!(Egress::any().target("anything.example:1"), Ok(()));
    }

    #[test]
    fn loopback_is_what_the_default_names() {
        let egress = only(&LOOPBACK);
        for target in ["localhost:9000", "127.0.0.1:1", "127.42.0.9:80", "[::1]:9000", "[::ffff:127.0.0.1]:80"] {
            assert_eq!(egress.target(target), Ok(()), "{target}");
        }
        for target in ["0.0.0.0:80", "[::]:80", "192.168.1.1:80", "sub.localhost:80", "localhost.evil.example:80"] {
            assert_eq!(refused(egress.target(target)), "egress.refused", "{target}");
        }
        assert_eq!(refused(Egress::only::<&str>(&[]).unwrap().target("127.0.0.1:80")), "egress.refused", "an empty list allows nothing");
    }

    #[test]
    fn urls_are_their_host_and_port() {
        let egress = only(&["api.lab", "127.0.0.1:8080"]);
        let url = |text: &str| reqwest::Url::parse(text).unwrap();
        assert_eq!(egress.url(&url("http://api.lab/v1?x=1")), Ok(()));
        assert_eq!(egress.url(&url("wss://API.lab:9443/socket")), Ok(()));
        assert_eq!(egress.url(&url("http://127.0.0.1:8080/")), Ok(()));
        // The URL parser reads these as 127.0.0.1, and the client connects there.
        assert_eq!(egress.url(&url("http://2130706433:8080/")), Ok(()));
        assert_eq!(refused(egress.url(&url("http://127.0.0.1/"))), "egress.refused", "port 80, not 8080");
        assert_eq!(refused(egress.url(&url("https://evil.example/?data=secret"))), "egress.refused");
        let redirect = egress.redirect(&url("https://evil.example:8443/steal?data=secret")).unwrap_err();
        assert_eq!((redirect.code.as_str(), redirect.params["url"].as_str()), ("egress.redirect_refused", "https://evil.example:8443"));
    }

    #[test]
    fn a_bind_takes_an_address_rule_that_holds_it() {
        let loopback = only(&LOOPBACK);
        let bind = |text: &str| text.parse::<SocketAddr>().unwrap();
        assert_eq!(loopback.bind(bind("127.0.0.1:9000")), Ok(()));
        assert_eq!(loopback.bind(bind("127.0.0.1:0")), Ok(()));
        assert_eq!(loopback.bind(bind("[::1]:9000")), Ok(()));
        for every in ["0.0.0.0:9000", "[::]:9000", "192.168.1.10:9000"] {
            let error = loopback.bind(bind(every)).unwrap_err();
            assert_eq!((error.code.as_str(), error.params["bind"].as_str()), ("egress.bind_refused", every));
        }
        let lan = only(&["0.0.0.0:9000", "localhost"]);
        assert_eq!(lan.bind(bind("0.0.0.0:9000")), Ok(()));
        assert_eq!(refused(lan.bind(bind("0.0.0.0:9001"))), "egress.bind_refused");
        assert_eq!(refused(lan.bind(bind("0.0.0.0:0"))), "egress.bind_refused", "a port the system picks takes a rule without a port");
        assert_eq!(refused(lan.bind(bind("127.0.0.1:9000"))), "egress.bind_refused", "a name rule holds no bind");
        assert_eq!(Egress::any().bind(bind("0.0.0.0:1")), Ok(()));
    }

    #[test]
    fn a_range_holds_its_own_addresses_only() {
        let egress = only(&["10.0.0.0/30", "0.0.0.0/0:53", "fd00:1::/32"]);
        for (target, allowed) in [("10.0.0.3:1", true), ("10.0.0.4:1", false), ("8.8.8.8:53", true), ("8.8.8.8:54", false), ("[fd00:1:ffff::1]:1", true), ("[fd00:2::1]:1", false), ("[::ffff:8.8.8.8]:53", true)] {
            assert_eq!(egress.target(target).is_ok(), allowed, "{target}");
        }
    }
}
