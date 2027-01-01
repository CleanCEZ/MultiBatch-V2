use crate::ui;
use std::net::UdpSocket;

pub const NAME: &str = "Show My IP";

pub fn run() -> ui::Result {
    match local_ip() {
        Ok(ip) => ui::field("Local IP", ip),
        Err(_) => ui::error("No local network connection found"),
    }
    let public = ureq::get("https://api.ipify.org").call()?.body_mut().read_to_string()?;
    ui::field("Public IP", public.trim());
    Ok(())
}

/// Asks Windows which address it would use to reach the internet. Sends nothing.
fn local_ip() -> std::io::Result<std::net::IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect("8.8.8.8:80")?;
    Ok(socket.local_addr()?.ip())
}
