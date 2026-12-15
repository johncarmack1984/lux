//! ANSI E1.31 (sACN) multicast output — for network DMX nodes like the
//! DMXKing eDMX1 Pro.
//!
//! Unlike the Enttec Open DMX USB (a "dumb" FTDI chip the host bit-bangs the
//! DMX waveform through), an sACN node receives DMX *frames* over the network
//! and generates the waveform itself. We build a standard E1.31 data packet
//! (root + framing + DMP layers, full 512-slot universe) and send it to the
//! universe's well-known multicast group `239.255.{hi}.{lo}` on UDP 5568.
//!
//! Multicast means we never need the node's IP address — the eDMX1 Pro (which
//! defaults to DHCP) subscribes to the multicast group for its configured
//! universe, so this is genuinely zero-config beyond matching the universe.
//!
//! Senders identify themselves with a per-process CID, a human-readable
//! source name, and a priority (E1.31: higher priority wins outright at the
//! receiver; equal priorities fall to the receiver's merge policy). Live
//! surfaces transmit at the default 100; the headless node transmits slightly
//! lower so a human hand on a fader anywhere on the LAN overrides it.

use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicU8, Ordering};

use crate::DmxSink;

/// E1.31 listens on UDP 5568 (ACN-defined).
const SACN_PORT: u16 = 5568;
/// Total packet length for a full 512-slot universe:
/// root layer (38) + framing layer (77) + DMP layer (523).
const PACKET_LEN: usize = 638;

/// The E1.31 default per-packet priority; live control surfaces send this.
pub const DEFAULT_PRIORITY: u8 = 100;

/// An sACN/E1.31 multicast sender bound to a single DMX universe.
pub struct SacnSink {
    socket: UdpSocket,
    dest: SocketAddrV4,
    universe: u16,
    /// Sender component identifier — stable for the life of the process.
    cid: [u8; 16],
    /// E1.31 per-packet priority (0..=200; see the module docs).
    priority: u8,
    /// Source name, shown by receiver tooling (64 bytes on the wire).
    source_name: String,
    /// Per-packet sequence number; receivers use it to spot lost/old packets.
    /// Wraps 255 -> 0 naturally via `AtomicU8`.
    sequence: AtomicU8,
}

impl SacnSink {
    /// Bind a sender for `universe` (1..=63999). When `interface` is given (a
    /// local NIC's IPv4), bind to it so multicast egresses that interface —
    /// needed on multi-homed machines (e.g. Wi-Fi + Ethernet) where the node
    /// hangs off a specific NIC. Otherwise bind `0.0.0.0` and let the OS route.
    pub fn new(
        universe: u16,
        interface: Option<Ipv4Addr>,
        priority: u8,
        source_name: &str,
    ) -> Result<Self, String> {
        if universe == 0 || universe > 63999 {
            return Err(format!("sACN universe {universe} out of range (1..=63999)"));
        }
        if priority > 200 {
            return Err(format!("sACN priority {priority} out of range (0..=200)"));
        }
        let bind_ip = interface.unwrap_or(Ipv4Addr::UNSPECIFIED);
        let socket = UdpSocket::bind((bind_ip, 0))
            .map_err(|e| format!("sACN socket bind to {bind_ip} failed: {e}"))?;
        // Universe N -> multicast group 239.255.{N>>8}.{N&0xff} (per E1.31).
        let group = Ipv4Addr::new(239, 255, (universe >> 8) as u8, (universe & 0xff) as u8);
        Ok(Self {
            socket,
            dest: SocketAddrV4::new(group, SACN_PORT),
            universe,
            cid: *uuid::Uuid::new_v4().as_bytes(),
            priority,
            source_name: source_name.to_owned(),
            sequence: AtomicU8::new(0),
        })
    }
}

impl SacnSink {
    /// Send three stream-terminated packets (E1.31-2018 §6.2.6) carrying the
    /// current channel data. Receivers that implement the spec hold last look
    /// instead of timing out to zero when they see the Stream_Terminated bit.
    /// The spec requires at least three packets so late-arriving receivers have
    /// a chance to see one.
    pub fn terminate(&self, channels: &[u8]) {
        for _ in 0..3 {
            let seq = self.sequence.fetch_add(1, Ordering::Relaxed);
            let mut packet = build_packet(
                &self.cid,
                self.universe,
                self.priority,
                &self.source_name,
                channels,
                seq,
            );
            // E1.31-2018 §6.2.6: bit 6 of the options byte = Stream_Terminated.
            packet[112] |= 0x40;
            let _ = self.socket.send_to(&packet, self.dest);
        }
    }
}

impl DmxSink for SacnSink {
    fn render(&self, channels: &[u8]) -> Result<(), String> {
        let seq = self.sequence.fetch_add(1, Ordering::Relaxed);
        let packet = build_packet(
            &self.cid,
            self.universe,
            self.priority,
            &self.source_name,
            channels,
            seq,
        );
        self.socket
            .send_to(&packet, self.dest)
            .map(|_| ())
            .map_err(|e| format!("sACN send to {} failed: {e}", self.dest))
    }
}

/// Build one E1.31 data packet carrying `channels` at DMX slots 1.. of
/// `universe`. Free function (not a method) so the byte layout is testable
/// without binding a socket. Layout follows ANSI E1.31-2018 §4.1.
fn build_packet(
    cid: &[u8; 16],
    universe: u16,
    priority: u8,
    source_name: &str,
    channels: &[u8],
    sequence: u8,
) -> [u8; PACKET_LEN] {
    let mut p = [0u8; PACKET_LEN];
    // PACKET_LEN (638) fits u16; the E1.31 PDU flags-and-length fields are u16.
    let packet_len = u16::try_from(PACKET_LEN).expect("PACKET_LEN (638) fits u16");

    // ---- Root layer (ACN root, 38 bytes) ----
    p[0..2].copy_from_slice(&0x0010u16.to_be_bytes()); // preamble size
                                                       // [2..4] post-amble size = 0
    p[4..16].copy_from_slice(b"ASC-E1.17\0\0\0"); // ACN packet identifier
    p[16..18].copy_from_slice(&(0x7000u16 | (packet_len - 16)).to_be_bytes()); // flags+length
    p[18..22].copy_from_slice(&4u32.to_be_bytes()); // VECTOR_ROOT_E131_DATA
    p[22..38].copy_from_slice(cid);

    // ---- Framing layer (77 bytes) ----
    p[38..40].copy_from_slice(&(0x7000u16 | (packet_len - 38)).to_be_bytes()); // flags+length
    p[40..44].copy_from_slice(&2u32.to_be_bytes()); // VECTOR_E131_DATA_PACKET
    let name = source_name.as_bytes();
    let n = name.len().min(63); // 64-byte field, null-terminated
    p[44..44 + n].copy_from_slice(&name[..n]);
    p[108] = priority; // 0..=200, 100 = default
                       // [109..111] synchronization address = 0 (unused)
    p[111] = sequence;
    // [112] options = 0 (not preview, not terminated)
    p[113..115].copy_from_slice(&universe.to_be_bytes());

    // ---- DMP layer (523 bytes) ----
    p[115..117].copy_from_slice(&(0x7000u16 | (packet_len - 115)).to_be_bytes()); // flags+length
    p[117] = 0x02; // VECTOR_DMP_SET_PROPERTY
    p[118] = 0xa1; // address type & data type
                   // [119..121] first property address = 0
    p[121..123].copy_from_slice(&1u16.to_be_bytes()); // address increment
    p[123..125].copy_from_slice(&513u16.to_be_bytes()); // property value count (start code + 512 slots)
                                                        // [125] DMX start code = 0
    let n = channels.len().min(512);
    p[126..126 + n].copy_from_slice(&channels[..n]); // slots 1.. carry the fixture channels

    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_layout_is_e131_conformant() {
        let cid = [0xABu8; 16];
        let channels = [10u8, 20, 30, 40, 50, 60];
        let p = build_packet(&cid, 1, 100, "lux", &channels, 7);

        assert_eq!(p.len(), 638);
        // Root layer
        assert_eq!(p[0..2], [0x00, 0x10]); // preamble size = 16
        assert_eq!(p[2..4], [0x00, 0x00]); // post-amble size = 0
        assert_eq!(p[4..16], *b"ASC-E1.17\0\0\0"); // ACN packet identifier
        assert_eq!(p[16..18], [0x72, 0x6e]); // flags(0x7) + length 622
        assert_eq!(p[18..22], [0, 0, 0, 4]); // VECTOR_ROOT_E131_DATA
        assert_eq!(p[22..38], cid);
        // Framing layer
        assert_eq!(p[38..40], [0x72, 0x58]); // flags(0x7) + length 600
        assert_eq!(p[40..44], [0, 0, 0, 2]); // VECTOR_E131_DATA_PACKET
        assert_eq!(p[44..47], *b"lux"); // source name
        assert_eq!(p[47], 0); // null padding after the name
        assert_eq!(p[108], 100); // priority
        assert_eq!(p[111], 7); // sequence
        assert_eq!(p[113..115], [0, 1]); // universe 1
                                         // DMP layer
        assert_eq!(p[115..117], [0x72, 0x0b]); // flags(0x7) + length 523
        assert_eq!(p[117], 0x02); // VECTOR_DMP_SET_PROPERTY
        assert_eq!(p[118], 0xa1); // address & data type
        assert_eq!(p[121..123], [0, 1]); // address increment
        assert_eq!(p[123..125], [0x02, 0x01]); // property value count = 513
        assert_eq!(p[125], 0x00); // DMX start code
        assert_eq!(p[126..132], channels); // fixture channels at slots 1..=6
        assert!(p[132..].iter().all(|&b| b == 0)); // remaining slots zeroed
    }

    #[test]
    fn priority_and_name_are_stamped() {
        let p = build_packet(&[0u8; 16], 1, 90, "lux-node on mini", &[], 0);
        assert_eq!(p[108], 90);
        assert_eq!(&p[44..60], b"lux-node on mini");

        // Over-long names truncate to the 63 bytes the null-terminated field holds.
        let long = "x".repeat(100);
        let p = build_packet(&[0u8; 16], 1, 90, &long, &[], 0);
        assert_eq!(p[44..107], [b'x'; 63]);
        assert_eq!(p[107], 0);
    }

    #[test]
    fn universe_maps_to_multicast_group() {
        let sink = SacnSink::new(1, None, DEFAULT_PRIORITY, "lux").unwrap();
        assert_eq!(
            sink.dest,
            SocketAddrV4::new(Ipv4Addr::new(239, 255, 0, 1), 5568)
        );
        // 300 = 0x012C -> 239.255.1.44
        let sink = SacnSink::new(300, None, DEFAULT_PRIORITY, "lux").unwrap();
        assert_eq!(sink.dest.ip(), &Ipv4Addr::new(239, 255, 1, 44));
    }

    #[test]
    fn terminate_sends_three_stream_terminated_packets_carrying_the_look() {
        let rx = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind receiver");
        rx.set_read_timeout(Some(std::time::Duration::from_millis(400)))
            .expect("receive timeout");
        let mut sink =
            SacnSink::new(7, Some(Ipv4Addr::LOCALHOST), DEFAULT_PRIORITY, "lux").expect("sink");
        sink.dest = SocketAddrV4::new(Ipv4Addr::LOCALHOST, rx.local_addr().expect("addr").port());
        let look = [10u8, 20, 30];
        let mut buf = [0u8; PACKET_LEN];

        sink.render(&look).expect("render");
        let n = rx.recv(&mut buf).expect("the render packet");
        let render = buf[..n].to_vec();
        assert_eq!(render[112], 0, "a data packet sets no options");

        sink.terminate(&look);
        let mut packets = Vec::new();
        while let Ok(n) = rx.recv(&mut buf) {
            packets.push(buf[..n].to_vec());
        }
        assert_eq!(packets.len(), 3, "E1.31-2018 §6.2.6 asks for three");
        let mut sequence = render[111];
        for packet in &packets {
            sequence = sequence.wrapping_add(1);
            assert_eq!(packet[112], 0x40, "Stream_Terminated, and no other option");
            assert_eq!(packet[111], sequence, "the sequence keeps counting");
            for i in (0..PACKET_LEN).filter(|i| *i != 111 && *i != 112) {
                assert_eq!(packet[i], render[i], "byte {i} differs from a data packet");
            }
        }
    }

    #[test]
    fn rejects_out_of_range_universe_and_priority() {
        assert!(SacnSink::new(0, None, DEFAULT_PRIORITY, "lux").is_err());
        assert!(SacnSink::new(64000, None, DEFAULT_PRIORITY, "lux").is_err());
        assert!(SacnSink::new(1, None, 201, "lux").is_err());
    }

    #[test]
    fn sequence_increments_and_wraps() {
        let sink = SacnSink::new(1, None, DEFAULT_PRIORITY, "lux").unwrap();
        // fetch_add returns the prior value; first render uses 0, then 1, 2...
        assert_eq!(sink.sequence.fetch_add(1, Ordering::Relaxed), 0);
        assert_eq!(sink.sequence.fetch_add(1, Ordering::Relaxed), 1);
        sink.sequence.store(255, Ordering::Relaxed);
        assert_eq!(sink.sequence.fetch_add(1, Ordering::Relaxed), 255);
        assert_eq!(sink.sequence.load(Ordering::Relaxed), 0); // wrapped
    }
}
