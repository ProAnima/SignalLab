//! Ports for tests that must name one before they bind it. Asking the system
//! for port 0 and letting go of it hands out a number the system soon gives to
//! someone else: any socket a neighbouring test opens for a moment takes one
//! from the same range. These come from below that range (Linux 32768 and up,
//! Windows and macOS 49152 and up), in blocks this process holds until it
//! ends, so neither a neighbouring test nor another test program has them.

use std::net::{TcpListener, UdpSocket};
use std::sync::Mutex;

const FIRST: u16 = 20_000;
const BLOCK: u16 = 100;
const BLOCKS: u16 = 120;

/// The blocks held, each by a listener on its first port, and the next port to look at.
static HELD: Mutex<(Vec<TcpListener>, u16)> = Mutex::new((Vec::new(), 0));

/// A loopback port free for UDP and TCP alike, never given twice in this process.
pub fn free_port() -> u16 {
    let mut held = HELD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    loop {
        if held.1.is_multiple_of(BLOCK) {
            // Any block will do; starting apart only saves looking at taken ones.
            let start = std::process::id() / 4;
            let (listener, first) = (0..BLOCKS)
                .map(|n| FIRST + ((start + u32::from(n)) % u32::from(BLOCKS)) as u16 * BLOCK)
                .find_map(|first| TcpListener::bind(("127.0.0.1", first)).ok().map(|listener| (listener, first)))
                .expect("a block of ports nobody holds");
            held.0.push(listener);
            held.1 = first + 1;
        }
        let port = held.1;
        held.1 += 1;
        if TcpListener::bind(("127.0.0.1", port)).is_ok() && UdpSocket::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
}
