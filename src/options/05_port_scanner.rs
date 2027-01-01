use crate::ui;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

pub const NAME: &str = "Port Scanner";

const THREADS: usize = 100;
const TIMEOUT: Duration = Duration::from_millis(800);
const COMMON: &[(u16, &str)] = &[
    (21, "ftp"), (22, "ssh"), (23, "telnet"), (25, "smtp"), (53, "dns"), (80, "http"),
    (110, "pop3"), (111, "rpcbind"), (135, "msrpc"), (139, "netbios"), (143, "imap"),
    (389, "ldap"), (443, "https"), (445, "smb"), (465, "smtps"), (587, "submission"),
    (993, "imaps"), (995, "pop3s"), (1433, "mssql"), (1521, "oracle"), (2049, "nfs"),
    (3000, "dev http"), (3306, "mysql"), (3389, "rdp"), (5432, "postgres"), (5900, "vnc"),
    (5985, "winrm"), (6379, "redis"), (8000, "http alt"), (8080, "http alt"),
    (8443, "https alt"), (9200, "elasticsearch"), (27017, "mongodb"),
];

pub fn run() -> ui::Result {
    ui::info("Only scan machines you own or have permission to test.");
    let host = ui::ask_host("Host or IP")?;
    let ports = parse_ports(&ui::ask("Ports (e.g. 80,443,1-1000 - Enter = common)")?)?;
    let target = (host.as_str(), 0).to_socket_addrs()?.next().ok_or("host not found")?;

    ui::line("");
    ui::info(&format!("Scanning {} port(s) on {}...", ports.len(), target.ip()));
    let open = scan(target, &ports);
    for port in &open {
        let service = COMMON.iter().find(|(p, _)| p == port).map_or("", |(_, name)| name);
        ui::field(&format!("{port}/tcp"), format!("open  {service}"));
    }
    ui::info(&format!("{} open port(s) found", open.len()));
    Ok(())
}

fn scan(target: SocketAddr, ports: &[u16]) -> Vec<u16> {
    let next = AtomicUsize::new(0);
    let open = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..THREADS.min(ports.len()) {
            scope.spawn(|| {
                while let Some(&port) = ports.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut addr = target;
                    addr.set_port(port);
                    if TcpStream::connect_timeout(&addr, TIMEOUT).is_ok() {
                        open.lock().unwrap().push(port);
                    }
                }
            });
        }
    });
    let mut open = open.into_inner().unwrap();
    open.sort();
    open
}

fn parse_ports(input: &str) -> ui::Result<Vec<u16>> {
    if input.is_empty() {
        return Ok(COMMON.iter().map(|(port, _)| *port).collect());
    }
    let mut ports = Vec::new();
    for part in input.split(',').map(str::trim) {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        match (first.trim().parse::<u16>(), last.trim().parse::<u16>()) {
            (Ok(first), Ok(last)) if first > 0 && first <= last => ports.extend(first..=last),
            _ => return Err(format!("'{part}' is not a valid port or range").into()),
        }
    }
    ports.sort();
    ports.dedup();
    Ok(ports)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_are_parsed() {
        assert_eq!(parse_ports("443, 80,80").unwrap(), [80, 443]);
        assert_eq!(parse_ports("1-3,2-4").unwrap(), [1, 2, 3, 4]);
        assert_eq!(parse_ports("").unwrap().len(), COMMON.len());
        for bad in ["0", "abc", "9-1", "70000", "80,"] {
            assert!(parse_ports(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn scan_finds_an_open_port() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = server.local_addr().unwrap();
        assert_eq!(scan(addr, &[addr.port()]), [addr.port()]);
    }
}
