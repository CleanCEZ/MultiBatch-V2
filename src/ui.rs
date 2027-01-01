//! Everything that is printed: colors, banner, menu, and helpers for the options.
use crate::window::{self, Scroll};
use crate::MenuOption;
use std::io::{self, Write};
use std::sync::Mutex;

pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
pub type Rgb = (u8, u8, u8);

// ---- Theme: change the two gradient colors here ----------------------------
pub const GRADIENT_START: Rgb = (0, 136, 255);
pub const GRADIENT_END: Rgb = (225, 135, 255);

const RED: Rgb = (255, 85, 85);
const GRAY: Rgb = (120, 120, 120);
const WHITE: Rgb = (230, 230, 230);
const BACKGROUND: Rgb = (0, 0, 0);

/// Empty space around the menu, in characters. Keep it even:
/// characters are twice as tall as wide, so top and bottom use half as many lines.
const MARGIN: usize = 4;
const MARGIN_LINES: usize = MARGIN / 2;
// ----------------------------------------------------------------------------

const BANNER: &str = include_str!("banner.txt");
const COLUMNS: usize = 3;

/// Every row printed since the menu was drawn, so long results can be scrolled.
static SCREEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Prints a row and remembers it. Rows that are too long continue on the next line.
fn emit(row: &str) {
    let margin = margin();
    for part in wrap(row, window::width().saturating_sub(margin.len()), &margin) {
        println!("{part}");
        SCREEN.lock().unwrap().push(part);
    }
}

fn wrap(row: &str, limit: usize, indent: &str) -> Vec<String> {
    let limit = limit.max(indent.len() + 10);
    let (mut parts, mut part, mut width) = (Vec::new(), String::new(), 0);
    let mut chars = row.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Color codes take no space on screen.
            part.push(c);
            for c in chars.by_ref() {
                part.push(c);
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        if width == limit {
            parts.push(std::mem::replace(&mut part, indent.to_string()));
            width = indent.len();
        }
        part.push(c);
        width += 1;
    }
    parts.push(part);
    parts
}

/// Called when something else writes to the window: the remembered rows are incomplete.
pub fn forget_screen() {
    SCREEN.lock().unwrap().clear();
}

fn mix(from: Rgb, to: Rgb, step: usize, steps: usize) -> Rgb {
    let t = if steps > 1 { step as f32 / (steps - 1) as f32 } else { 0.0 };
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    (channel(from.0, to.0), channel(from.1, to.1), channel(from.2, to.2))
}

fn paint(text: &str, (r, g, b): Rgb) -> String {
    let (wr, wg, wb) = WHITE;
    format!("\x1b[38;2;{r};{g};{b}m{text}\x1b[38;2;{wr};{wg};{wb}m")
}

fn clear() {
    let ((r, g, b), (br, bg, bb)) = (WHITE, BACKGROUND);
    print!("\x1b[38;2;{r};{g};{b}m\x1b[48;2;{br};{bg};{bb}m\x1b[2J\x1b[3J\x1b[H");
}

/// Gives the terminal back its own colors.
pub fn reset() {
    print!("\x1b[0m\x1b[2J\x1b[3J\x1b[H");
    let _ = io::stdout().flush();
}

fn banner_lines() -> Vec<&'static str> {
    BANNER.lines().filter(|l| !l.trim().is_empty()).collect()
}

fn banner_width() -> usize {
    banner_lines().iter().map(|l| l.chars().count()).max().unwrap_or(0)
}

/// Spaces that line text up with the left edge of the centered banner.
fn margin() -> String {
    match window::width().checked_sub(banner_width()) {
        Some(free) if free > 0 => " ".repeat(free / 2),
        _ => "  ".into(),
    }
}

/// Smallest window (columns, lines) that fits the menu with its margins.
pub fn menu_size(options: usize) -> (usize, usize) {
    // banner + 2 blank + options + exit + blank + prompt
    let lines = banner_lines().len() + options.div_ceil(COLUMNS).max(1) + 5;
    (banner_width() + 2 * MARGIN, lines + 2 * MARGIN_LINES)
}

/// Starts a prompt, scrolling if needed so the bottom margin stays free below it.
fn prompt(text: &str) {
    print!("{}\x1b[{MARGIN_LINES}A\r{}{text}", "\n".repeat(MARGIN_LINES), margin());
}

/// Shows a prompt and reads the answer. `None` means the input was closed.
fn read_answer(text: &str) -> Option<String> {
    prompt(text);
    let answer = read_line()?;
    SCREEN.lock().unwrap().push(format!("{}{text}{answer}", margin()));
    Some(answer)
}

pub fn draw_menu(options: &[MenuOption]) {
    clear();
    let _ = io::stdout().flush();
    window::fit_buffer();
    forget_screen();
    let lines = banner_lines();
    let banner_width = banner_width();
    let margin = margin();
    let window_width = window::width();

    for _ in 0..MARGIN_LINES {
        emit("");
    }
    if banner_width < window_width {
        for (i, line) in lines.iter().enumerate() {
            let color = mix(GRADIENT_START, GRADIENT_END, i, lines.len());
            emit(&format!("{margin}{}", paint(line, color)));
        }
    } else {
        // window too small for the art
        emit(&format!("{margin}{}", paint("MULTIBATCH-V2", GRADIENT_START)));
    }
    emit("");
    emit("");

    // Options run top to bottom, then left to right.
    let rows = options.len().div_ceil(COLUMNS).max(1);
    let longest = options.iter().map(|o| o.name.chars().count()).max().unwrap_or(0);
    let cell = (longest + 6).max(banner_width.min(window_width) / COLUMNS);
    for row in 0..rows {
        let mut line = format!("{margin}{}", paint("> ", GRAY));
        for (i, option) in options.iter().enumerate().skip(row).step_by(rows) {
            let text = format!("{:>2}) {}", i + 1, option.name);
            let color = mix(GRADIENT_START, GRADIENT_END, i, options.len());
            line += &paint(&format!("{text:<cell$}"), color);
        }
        emit(&line);
    }
    emit(&format!("{margin}{}", paint(">  0) Exit", GRAY)));
    emit("");
}

/// Reads the menu choice. `None` means the input was closed.
pub fn prompt_menu() -> Option<String> {
    read_answer("> ")
}

fn read_line() -> Option<String> {
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(n) if n > 0 => Some(line.trim().to_string()),
        _ => None,
    }
}

/// Waits for Enter. Results longer than the window can be scrolled meanwhile.
pub fn pause() {
    emit("");
    let rows = SCREEN.lock().unwrap().clone();
    let page = || window::height().saturating_sub(MARGIN_LINES + 1).max(1);

    if rows.len() <= page() || !window::can_scroll() {
        prompt(&paint("Press Enter to go back to the menu...", GRAY));
        read_line();
        return;
    }

    let hint = paint("Up/Down or mouse wheel to scroll, Enter to go back to the menu...", GRAY);
    prompt(&hint);
    let mut top = rows.len() - page();
    loop {
        let _ = io::stdout().flush();
        let page = page();
        let step = match window::read_scroll() {
            Scroll::Lines(n) => n,
            Scroll::Pages(n) => n * page as isize,
            Scroll::Done => return,
        };
        top = top.saturating_add_signed(step).min(rows.len().saturating_sub(page));
        print!("\x1b[?25l\x1b[H"); // hide the cursor, go to the top left
        for row in rows.iter().skip(top).take(page - 1) {
            print!("\x1b[2K{row}\r\n");
        }
        print!("\x1b[2K\r\n\x1b[2K{}{hint}\x1b[?25h", margin());
    }
}

// ---- Helpers for options ---------------------------------------------------

/// Prints a plain line, lined up with the banner.
pub fn line(text: &str) {
    emit(&format!("{}{text}", margin()));
}

/// Prints an aligned `label : value` line.
pub fn field(label: &str, value: impl std::fmt::Display) {
    line(&format!("{} : {value}", paint(&format!("{label:<18}"), GRADIENT_START)));
}

pub fn info(text: &str) {
    line(&paint(text, GRAY));
}

pub fn error(text: &str) {
    line(&paint(&format!("[!] {text}"), RED));
}

/// Asks a question and returns the answer (may be empty).
pub fn ask(question: &str) -> Result<String> {
    read_answer(&format!("{} > ", paint(question, GRADIENT_START))).ok_or_else(|| "input closed".into())
}

/// Asks for a host name or IP. Also accepts a pasted URL.
pub fn ask_host(question: &str) -> Result<String> {
    Ok(clean_host(&ask(question)?)?.to_string())
}

fn clean_host(input: &str) -> Result<&str> {
    let host = input.split_once("://").map_or(input, |(_, rest)| rest);
    let host = host.split('/').next().unwrap_or("");
    // "name:port" -> "name", but leave IPv6 addresses alone
    let host = match host.split_once(':') {
        Some((name, port)) if !port.contains(':') => name,
        _ => host,
    };
    let valid = |c: char| c.is_alphanumeric() || ".-_:%".contains(c);
    if host.is_empty() || host.starts_with('-') || !host.chars().all(valid) {
        return Err("that is not a valid host name or IP".into());
    }
    Ok(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_hits_both_colors() {
        assert_eq!(mix(GRADIENT_START, GRADIENT_END, 0, 6), GRADIENT_START);
        assert_eq!(mix(GRADIENT_START, GRADIENT_END, 5, 6), GRADIENT_END);
        assert_eq!(mix(GRADIENT_START, GRADIENT_END, 0, 1), GRADIENT_START);
    }

    #[test]
    fn long_rows_wrap_inside_the_margins() {
        assert_eq!(wrap("  short", 20, "  "), ["  short"]);
        assert_eq!(wrap("", 20, "  "), [""]);
        assert_eq!(wrap("  abcdefghijklmn", 12, "  "), ["  abcdefghij", "  klmn"]);
        // color codes are not counted
        assert_eq!(wrap("\x1b[31mabcdefghijkl\x1b[0m", 12, "  ").len(), 1);
    }

    #[test]
    fn window_fits_the_menu() {
        let (width, lines) = menu_size(6);
        assert_eq!((width - banner_width()) / 2, MARGIN);
        assert_eq!(lines, 6 + 2 + 5 + 2 * MARGIN_LINES);
        assert_eq!(menu_size(7).1, lines + 1); // a third row of options
    }

    #[test]
    fn host_is_cleaned() {
        assert_eq!(clean_host("example.com").unwrap(), "example.com");
        assert_eq!(clean_host("https://example.com:8080/a/b").unwrap(), "example.com");
        assert_eq!(clean_host("::1").unwrap(), "::1");
    }

    #[test]
    fn bad_hosts_are_rejected() {
        for bad in ["", "-t", "a b", "a&calc", "/?"] {
            assert!(clean_host(bad).is_err(), "{bad:?} should be rejected");
        }
    }
}
