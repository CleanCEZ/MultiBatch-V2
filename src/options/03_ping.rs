use crate::{ui, window};

pub const NAME: &str = "Ping Host";

pub fn run() -> ui::Result {
    let host = ui::ask_host("Host or IP")?;
    window::run_aligned("ping", &["-n", "4", &host])
}
