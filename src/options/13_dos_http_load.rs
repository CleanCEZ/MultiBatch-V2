use crate::ui;
use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub const NAME: &str = "HTTP Load / DoS Test";

pub fn run() -> ui::Result {
    ui::info("Only send this to hosts you own or have permission to load.");
    let host = ui::ask_host("Host")?;
    let port: u16 = ui::ask("Port")?.parse().map_err(|_| "bad port")?;
    let seconds: u64 = ui::ask("Duration seconds")?.parse().map_err(|_| "bad duration")?;
    let threads: usize = ui::ask("Concurrent threads (1-64)")?.parse().map_err(|_| "bad count")?;
    if seconds == 0 || seconds > 120 { return Err("duration 1-120s".into()); }
    if threads == 0 || threads > 64 { return Err("threads 1-64".into()); }

    let addr: SocketAddr = format!("{host}:{port}").parse().map_err(|_| "bad address")?;
    let sent = Arc::new(AtomicUsize::new(0));
    let errors = Arc::new(AtomicUsize::new(0));
    let deadline = Instant::now() + Duration::from_secs(seconds);
    ui::info("Starting...");
    thread::scope(|s| {
        for _ in 0..threads {
            let sent = Arc::clone(&sent);
            let errors = Arc::clone(&errors);
            let host = host.clone();
            s.spawn(move || {
                while Instant::now() < deadline {
                    match TcpStream::connect_timeout(&addr, Duration::from_millis(500)) {
                        Ok(mut stream) => {
                            let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
                            let req = format!("GET / HTTP/1.0\r\nHost: {host}\r\n\r\n");
                            if stream.write_all(req.as_bytes()).is_err() {
                                errors.fetch_add(1, Ordering::Relaxed);
                            } else {
                                sent.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                        Err(_) => { errors.fetch_add(1, Ordering::Relaxed); }
                    }
                }
            });
        }
    });
    ui::line("");
    ui::field("Requests sent", sent.load(Ordering::Relaxed));
    ui::field("Connection errors", errors.load(Ordering::Relaxed));
    ui::info("Single-host load generator, not a botnet.");
    Ok(())
}
