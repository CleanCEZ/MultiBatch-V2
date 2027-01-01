use crate::ui;

pub const NAME: &str = "Phone Lookup";

pub fn run() -> ui::Result {
    let phone = ui::ask("Phone number (with country code, e.g. +31612345678)")?;
    let phone = phone.trim().replace([' ', '-', '(', ')'], "");
    if phone.is_empty() || !phone.starts_with('+') || phone.len() < 7 {
        return Err("use international format starting with +".into());
    }
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 || digits.len() > 15 {
        return Err("number length looks wrong (8-15 digits after +)".into());
    }
    ui::line("");
    ui::field("Number", &phone);
    ui::field("Country code", &digits[..digits.len().min(3)]);
    for (label, url) in [
        ("Truecaller", format!("https://www.truecaller.com/search/{}", phone)),
        ("Sync.me", format!("https://sync.me/search?num={}", phone)),
    ] {
        ui::field(label, &url);
    }
    ui::info("Free lookup is via public directories; no offline name DB ships here.");
    Ok(())
}
