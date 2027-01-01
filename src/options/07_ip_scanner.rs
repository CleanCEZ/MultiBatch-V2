use crate::ui;
use std::net::{IpAddr, Ipv4Addr, TcpStream, ToSocketAddrs};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

pub const NAME: &str = "IP Scanner";

const THREADS: usize = 200;
const TIMEOUT: Duration = Duration::from_millis(600);
const PORTS: &[u16] = &[80, 443, 22, 445];

pub fn run() -> ui::Result {
    ui::info("Only scan machines you own or have permission to test.");
    let input = ui::ask("Range (e.g. 192.168.1.0/24 or 10.0.0.1-50)")?;
    let ips = parse_range(&input)?;
    ui::info(&format!("Scanning {} hosts...", ips.len()));

    let next = AtomicUsize::new(0);
    let found = Mutex::new(Vec::<IpAddr>::new());
    thread::scope(|scope| {
        for _ in 0..THREADS.min(ips.len()) {
            let mut addr = match (ip.to_string().as_str(), 0).to_socket_addrs() {
                while let Some(ip) = ips.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut addr = match (ip.to_string().as_str(), 0).to_socket_addrs() {
                        Ok(mut it) => match it.next() { Some(a) => a, None => continue },
                        Err(_) => continue,
                    };
                    let mut alive = false;
                    for &port in PORTS {
                        addr.set_port(port);
                        if TcpStream::connect_timeout(&addr, TIMEOUT).is_ok() { alive = true; break; }
                    }
                    if alive { found.lock().unwrap().push(*ip); }
                }
            });
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort();
    ui::line("");
    for ip in &found { ui::field("Up", ip); }
    ui::info(&format!("{} host(s) responded", found.len()));
    Ok(())
}

fn parse_range(input: &str) -> ui::Result<Vec<IpAddr>> {
    let input = input.trim();
    if let Some((base, bits)) = input.split_once('/') {
        let bits: u8 = bits.parse().map_err(|_| "bad CIDR prefix")?;
        if bits < 24 || bits > 32 { return Err("range too large; use /24 or smaller".into()); }
        let base: Ipv4Addr = base.parse().map_err(|_| "bad IPv4 address")?;
        let count = 1usize << (32 - bits);
        let mut out = Vec::new();
        let prefix = u32::from(base) & !(count as u32 - 1);
        for i in 0..count {
            let ip = Ipv4Addr::from(prefix + i as u32);
            if ip.octets()[3] != 0 && ip.octets()[3] != 255 { out.push(IpAddr::V4(ip)); }
        }
        return Ok(out);
    }
    if let Some((a, b)) = input.split_once('-') {
        let last = b.trim().parse::<u8>().map_err(|_| "bad end of range")?;
        let base: Ipv4Addr = a.trim().parse().map_err(|_| "bad IPv4 address")?;
        let mut out = Vec::new();
        let p = base.octets();
        for x in p[3]..=last { out.push(IpAddr::V4(Ipv4Addr::new(p[0], p[1], p[2], x))); }
        return Ok(out);
    }
    let one: IpAddr = input.parse().map_err(|_| "enter an IP, CIDR or range")?;
    Ok(vec![one])
}
