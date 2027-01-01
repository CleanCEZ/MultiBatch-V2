use crate::{ui, window};

pub const NAME: &str = "Traceroute";

pub fn run() -> ui::Result {
    let host = ui::ask_host("Host or IP")?;
    ui::info("Ctrl+C stops the trace");
    window::run_aligned("tracert", &["-d", "-w", "1000", &host])
}
