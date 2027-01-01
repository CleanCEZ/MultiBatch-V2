use crate::ui;

pub const NAME: &str = "HTTP Headers";

pub fn run() -> ui::Result {
    let mut url = ui::ask("URL")?;
    if url.is_empty() {
        return Err("no URL given".into());
    }
    if !url.contains("://") {
        url = format!("https://{url}");
    }
    // Show 4xx/5xx answers too instead of treating them as errors.
    let response = ureq::get(&url).config().http_status_as_error(false).build().call()?;
    ui::line("");
    ui::field("Status", response.status());
    for (name, value) in response.headers() {
        ui::field(name.as_str(), String::from_utf8_lossy(value.as_bytes()));
    }
    Ok(())
}
