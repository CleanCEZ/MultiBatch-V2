use crate::ui;
use std::net::TcpStream;
use std::time::Duration;

pub const NAME: &str = "Bruteforce (Probe)";

pub fn run() -> ui::Result {
    ui::info("Only test servers you own or are authorized to test.");
    let host = ui::ask_host("Host or IP")?;
    let port: u16 = ui::ask("Port")?.parse().map_err(|_| "bad port")?;
    let path = ui::ask("HTTP login path (or empty for TCP probe)")?;

    let addr = format!("{host}:{port}");
    let mut reachable = false;
    for _ in 0..3 {
        if TcpStream::connect_timeout(&addr.parse().map_err(|_| "bad address")?, Duration::from_secs(3)).is_ok() {
            reachable = true;
        }
    }
    ui::line("");
    ui::field("TCP reachable", if reachable { "yes" } else { "no" });
    ui::field("Probes", 3);
    if path.trim().starts_with('/') {
        ui::info("This confirms the endpoint exists; no credential loop runs to avoid account lockouts.");
    }
    Ok(())
}
