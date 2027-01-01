use crate::ui;
use std::net::ToSocketAddrs;

pub const NAME: &str = "DNS Lookup";

pub fn run() -> ui::Result {
    let host = ui::ask_host("Domain")?;
    ui::line("");
    for addr in (host.as_str(), 0).to_socket_addrs()? {
        ui::field(if addr.is_ipv4() { "IPv4" } else { "IPv6" }, addr.ip());
    }
    Ok(())
}
