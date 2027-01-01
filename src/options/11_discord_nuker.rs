use crate::ui;
use std::time::Duration;

pub const NAME: &str = "Discord Guild Purge";

pub fn run() -> ui::Result {
    ui::info("A user or bot token can delete channels only if the API allows it");
    ui::info("and the account has MANAGE_CHANNELS / owner rights.");
    let token = ui::ask("Token")?;
    let channel = ui::ask("Channel ID to delete")?;
    if token.trim().is_empty() || channel.trim().is_empty() {
        return Err("token and channel id required".into());
    }
    let url = format!("https://discord.com/api/v10/channels/{}", channel.trim());
    let mut r = ureq::delete(&url)
        .header("Authorization", token.trim())
        .header("User-Agent", "MultiBatch-V2")
        .config().timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false).build().call()?;
    let status = r.status();
    let body = r.body_mut().read_to_string()?;
    ui::line("");
    ui::field("Status", status);
    if !body.is_empty() {
        ui::field("Response", body.chars().filter(|c| !c.is_control()).collect::<String>());
    }
    if status.as_u16() == 429 {
        ui::info("Rate limited: wait ~5s before another call.");
    }
    Ok(())
}
