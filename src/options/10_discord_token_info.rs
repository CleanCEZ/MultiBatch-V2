use crate::ui;
use std::time::Duration;

pub const NAME: &str = "Discord Token Info";

pub fn run() -> ui::Result {
    let token = ui::ask("Paste the Discord token")?;
    let token = token.trim().trim_matches('"').to_string();
    if token.is_empty() { return Err("no token given".into()); }
    if let Some(payload) = token.split('.').nth(1).and_then(decode_b64url) {
        ui::line("");
        ui::field("Payload (decoded)", String::from_utf8_lossy(&payload));
    }
    ui::line("");

    if token.contains('.') {
        let mut r = ureq::get("https://discord.com/api/v10/users/@me")
            .header("Authorization", &token)
            .header("User-Agent", "MultiBatch-V2")
            .config().timeout_global(Some(Duration::from_secs(10)))
            .http_status_as_error(false).build().call()?;
        let status = r.status();
        let body = r.body_mut().read_to_string()?;
        ui::field("API status", status);
        ui::field("Result", if status.is_success() { "VALID (live user token)".to_string() }
            else if status.as_u16() == 401 { "INVALID or expired".to_string() }
            else { format!("HTTP {status}") });
        if status.is_success() { ui::field("Account", sanitize(&body, 180)); }
    } else {
        ui::info("Format is not JWT-style; checked format only.");
    }
    Ok(())
}

fn sanitize(s: &str, n: usize) -> String {
    let clean: String = s.chars().filter(|c| !c.is_control()).collect();
    if clean.len() > n { format!("{}...", &clean[..n]) } else { clean }
}

fn decode_b64url(s: &str) -> Option<Vec<u8>> {
    let table = |c: u8| -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'-' => Some(62),
            b'_' => Some(63),
            b'=' => Some(64),
            _ => None,
        }
    };
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0u8;
    for &c in s.as_bytes() {
        let v = table(c)?;
        if v == 64 { break; }
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    if out.is_empty() { None } else { Some(out) }
}
