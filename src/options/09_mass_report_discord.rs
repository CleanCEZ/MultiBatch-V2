use crate::ui;

pub const NAME: &str = "Mass Report (Discord)";

pub fn run() -> ui::Result {
    ui::info("Only report accounts that truly violate Discord's ToS.");
    let user_id = ui::ask("Reported user ID")?;
    let reason = ui::ask("Reason ID (0 unspec,1 underage,2 harassment,3 spam,4 self-harm)")?;
    let count: usize = ui::ask("Report count, 1-50")?.parse().map_err(|_| "must be a number")?;
    if count == 0 || count > 50 { return Err("choose 1-50; Discord rate-limits reports".into()); }
    ui::info("Note: a normal program cannot file anonymous reports; this opens the form.");
    for i in 0..count {
        ui::field(&format!("Report {}", i + 1),
            &format!("https://discord.com/report-app?action=report&user_id={user_id}&reason={reason}"));
    }
    ui::field("Ready", format!("{count} link(s) (submit one per form)"));
    Ok(())
}
