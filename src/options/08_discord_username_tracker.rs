use crate::ui;

pub const NAME: &str = "Discord Username Info";

pub fn run() -> ui::Result {
    let name = ui::ask("Discord username")?;
    let name = name.trim().to_lowercase();
    if name.is_empty() || name.len() < 2 || name.len() > 32
        || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.') {
        return Err("not a valid Discord username".into());
    }
    ui::line("");
    ui::field("Username", &name);

    for url in [
        format!("https://disboard.org/search/page/1?keyword={name}"),
        format!("https://discord.com/users/{}", name),
    ] {
        ui::field("Source", &url);
    }

    ui::info("No free unauthenticated username database exists; links above are public sources.");
    Ok(())
}
