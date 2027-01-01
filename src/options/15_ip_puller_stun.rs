use crate::ui;
use std::collections::HashSet;
use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

pub const NAME: &str = "STUN IP Puller";

pub fn run() -> ui::Result {
    // Runtime check: is Npcap installed on this machine?
    let mut devices = match pcap::Device::list() {
        Ok(list) => list,
        Err(_) => {
            ui::error("Npcap is not installed (pcap: no wpcap.dll).");
            ui::info("Install it from https://npcap.com with 'WinPcap API-compatible mode' enabled.");
            return Ok(());
        }
    };
    if devices.is_empty() {
        ui::error("Npcap is installed but returned no interfaces.");
        return Ok(());
    }

    let device = devices
        .iter()
        .position(|d| d.addresses.iter().any(|a| a.addr.is_ipv4()))
        .map(|i| devices.remove(i))
        .ok_or("no IPv4 interface found")?;

    ui::info("Requires Administrator and Npcap (WinPcap API-compatible mode).");
    ui::info("Join the WhatsApp call first; this captures live STUN traffic.");
    let secs: u64 = ui::ask("Capture seconds (Enter = 15)")?.trim().parse().unwrap_or(15);
    let secs = if secs == 0 || secs > 60 { 15 } else { secs };

    ui::line("");
    ui::field("Interface", &device.name);

    let mut cap = pcap::Capture::from_device(device)
        .map_err(|e| format!("open failed: {e}"))?
        .promisc(false)
        .snaplen(65535)
        .timeout(1000)
        .open()
        .map_err(|e| format!("open failed: {e}"))?;
    let _ = cap.filter("udp and (port 3478 or port 5349 or portrange 49152-65535)", true);

    ui::info(&format!("Capturing UDP/STUN for {secs}s..."));
    let deadline = Instant::now() + Duration::from_secs(secs);
    let mut seen: HashSet<Ipv4Addr> = HashSet::new();
    let mut packet_count = 0u32;

    while Instant::now() < deadline {
        match cap.next_packet() {
            Ok(packet) => {
                packet_count += 1;
                for ip in parse_stun(packet.data) {
                    if seen.insert(ip) {
                        report(ip);
                    }
                }
            }
            Err(pcap::Error::TimeoutExpired) => {}
            Err(e) => { ui::error(&format!("capture error: {e}")); break; }
        }
    }

    ui::line("");
    ui::info(&format!("{packet_count} packet(s) inspected, {} candidate(s) found", seen.len()));
    if seen.is_empty() {
        ui::info("No STUN candidates. Make sure the call is active and the traffic uses the selected interface.");
    } else {
        ui::info("Reminder: a candidate is the exit address (WAN/relay), not a device identity.");
    }
    Ok(())
}

fn report(ip: Ipv4Addr) {
    let kind = classify(ip);
    ui::field(&format!("Candidate ({kind})"), ip);
}

fn classify(ip: Ipv4Addr) -> &'static str {
    let o = ip.octets();
    if ip.is_private() {
        return "LAN/private";
    }
    if ip.is_loopback() || ip.is_link_local() {
        return "local";
    }
    if o[0] == 157 || o[0] == 195 || (o[0] == 31 && o[1] == 13) {
        return "relay? (server-like)";
    }
    "peer/public"
}

/// Minimal STUN decoder. Walks the attributes and returns any IPv4 address from the
/// XOR-MAPPED-ADDRESS / XOR-PEER-ADDRESS values (XOR mask = 0x2112A442).
fn parse_stun(buf: &[u8]) -> Vec<Ipv4Addr> {
    let mut out = Vec::new();
    if buf.len() < 28 { return out; }

    let ihl = (buf[0] & 0x0F) as usize * 4;
    if ihl < 20 || buf.len() < ihl + 8 { return out; }
    let payload = &buf[ihl + 8..];
    if payload.len() < 20 { return out; }
    if payload[0] >> 6 != 0 { return out; }
    let magic = u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]);
    if magic != 0x2112A442 { return out; }

    let mut off = 20;
    while off + 4 <= payload.len() {
        let len = u16::from_be_bytes([payload[off + 2], payload[off + 3]]) as usize;
        if off + 4 + len > payload.len() { break; }
        let attr_type = u16::from_be_bytes([payload[off], payload[off + 1]]);
        let val = &payload[off + 4..off + 4 + len];
        if matches!(attr_type, 0x0020 | 0x0012 | 0x8009 | 0x0001) && val.len() >= 8 {
            if let Some(ip) = extract_ipv4(val) { out.push(ip); }
        }
        off += 4 + len + (4 - len % 4) % 4;
    }
    out
}

fn extract_ipv4(val: &[u8]) -> Option<Ipv4Addr> {
    let family = val[1];
    if family != 0x01 { return None; }
    let x = u32::from_be_bytes([val[4], val[5], val[6], val[7]]);
    let ip = Ipv4Addr::from(x ^ 0x2112A442);
    if ip.is_unspecified() || ip.is_broadcast() { None } else { Some(ip) }
}
