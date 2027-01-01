//! Opens and configures the app's own console window.
//!
//! Windows Terminal doesn't let programs choose the window size, so a
//! double-click restarts the app inside the classic console (conhost), which does.
//! When started from an existing shell, the app just runs there.

// ---- Window: change it here. Its width follows the banner. -----------------
/// Height compared to the width: 0.5 = half as tall as wide, 1.0 = square.
#[cfg(windows)]
const HEIGHT_RATIO: f32 = 0.641; // 874 x 560 pixels
#[cfg(windows)]
const FONT_SIZE: i16 = 16; // characters are 8x16 pixels: exactly twice as tall as wide
// ----------------------------------------------------------------------------

#[cfg(windows)]
pub use win::*;

#[cfg(windows)]
mod win {
    use super::*;
    use crate::ui;
    use std::io::{BufRead, BufReader};
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use std::{env, mem, ptr, thread};
    use windows_sys::Win32::Foundation::{HANDLE, RECT};
    use windows_sys::Win32::Globalization::{GetOEMCP, MultiByteToWideChar};
    use windows_sys::Win32::Graphics::Dwm::*;
    use windows_sys::Win32::System::Console::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const OWN_WINDOW: &str = "--own-window";

    fn in_own_window() -> bool {
        env::args().any(|arg| arg == OWN_WINDOW)
    }

    /// Returns true if the app was restarted in a new window.
    pub fn open_own_window() -> bool {
        if in_own_window() {
            return false;
        }
        // 0 = no console at all, 1 = a console opened just for us: a double-click.
        // 2 or more = we share the console of a shell.
        let mut pids = [0u32; 2];
        if unsafe { GetConsoleProcessList(pids.as_mut_ptr(), 2) } > 1 {
            return false;
        }
        let Ok(exe) = env::current_exe() else { return false };
        let system = env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        Command::new(format!(r"{system}\System32\conhost.exe"))
            .raw_arg(format!("\"{}\" {OWN_WINDOW}", exe.display()))
            .spawn()
            .is_ok()
    }

    pub fn setup(menu_size: (usize, usize)) {
        unsafe {
            let out = GetStdHandle(STD_OUTPUT_HANDLE);
            SetConsoleOutputCP(65001);
            let mut mode = 0;
            if GetConsoleMode(out, &mut mode) != 0 {
                SetConsoleMode(out, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
            SetConsoleCtrlHandler(Some(on_ctrl), 1);
            let title: Vec<u16> = "MultiBatch-V2\0".encode_utf16().collect();
            SetConsoleTitleW(title.as_ptr());

            if in_own_window() {
                set_icon();
                set_font(out);
                set_black_background(out);
                set_size(out, menu_size.0 as i16, menu_size.1 as i16);
                shape_window(out, menu_size.0 as i32);
                // Resizing the window by hand would bring the scrollbar back.
                thread::spawn(|| loop {
                    thread::sleep(Duration::from_millis(100));
                    fit_buffer();
                });
            }
        }
    }

    /// Shows the exe's icon in the title bar and the taskbar.
    unsafe fn set_icon() {
        unsafe {
            let sizes = [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)];
            for (kind, metric) in sizes {
                let (exe, size) = (GetModuleHandleW(ptr::null()), GetSystemMetrics(metric));
                let id = ptr::without_provenance(1); // the icon set in build.rs
                let icon = LoadImageW(exe, id, IMAGE_ICON, size, size, LR_DEFAULTCOLOR);
                if !icon.is_null() {
                    SendMessageW(GetConsoleWindow(), WM_SETICON, kind as usize, icon as isize);
                }
            }
        }
    }

    unsafe fn set_font(out: HANDLE) {
        unsafe {
            let mut font: CONSOLE_FONT_INFOEX = mem::zeroed();
            font.cbSize = mem::size_of::<CONSOLE_FONT_INFOEX>() as u32;
            font.dwFontSize = COORD { X: 0, Y: FONT_SIZE };
            font.FontFamily = 54; // TrueType, fixed pitch
            font.FontWeight = 400;
            for (slot, c) in font.FaceName.iter_mut().zip("Consolas".encode_utf16()) {
                *slot = c;
            }
            SetCurrentConsoleFontEx(out, 0, &font);
        }
    }

    /// The console's default "black" is #0C0C0C; make it real black.
    unsafe fn set_black_background(out: HANDLE) {
        unsafe {
            let mut info: CONSOLE_SCREEN_BUFFER_INFOEX = mem::zeroed();
            info.cbSize = mem::size_of::<CONSOLE_SCREEN_BUFFER_INFOEX>() as u32;
            if GetConsoleScreenBufferInfoEx(out, &mut info) != 0 {
                info.ColorTable[0] = 0;
                info.wAttributes = 0x07;
                SetConsoleScreenBufferInfoEx(out, &info);
            }
        }
    }

    unsafe fn set_size(out: HANDLE, width: i16, height: i16) {
        unsafe {
            let max = GetLargestConsoleWindowSize(out);
            let (w, h) = match (max.X, max.Y) {
                (0, _) | (_, 0) => (width, height),
                _ => (width.min(max.X), height.min(max.Y)),
            };
            // The buffer can't be smaller than the window, so shrink the window first.
            let tiny = SMALL_RECT { Left: 0, Top: 0, Right: 0, Bottom: 0 };
            let full = SMALL_RECT { Left: 0, Top: 0, Right: w - 1, Bottom: h - 1 };
            SetConsoleWindowInfo(out, 1, &tiny);
            SetConsoleScreenBufferSize(out, COORD { X: w, Y: h });
            SetConsoleWindowInfo(out, 1, &full);
        }
    }

    fn char_width(out: HANDLE) -> i32 {
        unsafe {
            let mut font: CONSOLE_FONT_INFO = mem::zeroed();
            GetCurrentConsoleFont(out, 0, &mut font);
            GetConsoleFontSize(out, font.nFont).X as i32
        }
    }

    /// Set when a scrollbar was just removed: the space it took is free again.
    static SCROLLBAR_REMOVED: AtomicBool = AtomicBool::new(false);

    /// Keeps the text area as big as the window: nothing to scroll, so no scrollbar.
    pub fn fit_buffer() {
        if !in_own_window() {
            return;
        }
        unsafe {
            let out = GetStdHandle(STD_OUTPUT_HANDLE);
            let mut info: CONSOLE_SCREEN_BUFFER_INFO = mem::zeroed();
            if GetConsoleScreenBufferInfo(out, &mut info) != 0 {
                let w = info.srWindow.Right - info.srWindow.Left + 1;
                let h = info.srWindow.Bottom - info.srWindow.Top + 1;
                if info.dwSize.X > w || info.dwSize.Y > h {
                    SetConsoleScreenBufferSize(out, COORD { X: w, Y: h });
                    SCROLLBAR_REMOVED.store(true, Ordering::SeqCst);
                } else if SCROLLBAR_REMOVED.swap(false, Ordering::SeqCst) {
                    let mut client: RECT = mem::zeroed();
                    GetClientRect(GetConsoleWindow(), &mut client);
                    let columns = (client.right / char_width(out).max(1)) as i16;
                    if columns > w {
                        let full = SMALL_RECT { Left: 0, Top: 0, Right: columns - 1, Bottom: h - 1 };
                        SetConsoleScreenBufferSize(out, COORD { X: columns, Y: h });
                        SetConsoleWindowInfo(out, 1, &full);
                    }
                }
            }
        }
    }

    /// Applies `HEIGHT_RATIO` and puts the window in the middle of the screen.
    unsafe fn shape_window(out: HANDLE, columns: i32) {
        unsafe {
            let window = GetConsoleWindow();
            let char_width = char_width(out);

            // The console applies the new size a moment later: wait for it.
            let mut client: RECT = mem::zeroed();
            for _ in 0..50 {
                GetClientRect(window, &mut client);
                if client.right == columns * char_width {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }

            let (mut outer, mut visible, mut screen): (RECT, RECT, RECT) = mem::zeroed();
            GetWindowRect(window, &mut outer);
            // Windows adds invisible borders around windows; measure what is really seen.
            let attribute = DWMWA_EXTENDED_FRAME_BOUNDS as u32;
            let size = mem::size_of::<RECT>() as u32;
            if DwmGetWindowAttribute(window, attribute, (&raw mut visible).cast(), size) != 0 {
                visible = outer;
            }
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut screen).cast(), 0);

            let width = outer.right - outer.left;
            let menu_height = outer.bottom - outer.top;
            let invisible = menu_height - (visible.bottom - visible.top);
            let wanted = ((visible.right - visible.left) as f32 * HEIGHT_RATIO).round() as i32;
            // Never cut the menu off, never go past the screen.
            let height = (wanted + invisible).max(menu_height).min(screen.bottom - screen.top);
            let x = screen.left + (screen.right - screen.left - width) / 2;
            let y = screen.top + (screen.bottom - screen.top - height) / 2;
            SetWindowPos(window, ptr::null_mut(), x, y, width, height, SWP_NOZORDER);
        }
    }

    fn visible_size() -> Option<(usize, usize)> {
        unsafe {
            let mut info: CONSOLE_SCREEN_BUFFER_INFO = mem::zeroed();
            if GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info) == 0 {
                return None;
            }
            let window = info.srWindow;
            Some(((window.Right - window.Left + 1) as usize, (window.Bottom - window.Top + 1) as usize))
        }
    }

    /// Visible width in characters.
    pub fn width() -> usize {
        visible_size().map_or(120, |(width, _)| width)
    }

    /// Visible height in lines.
    pub fn height() -> usize {
        visible_size().map_or(30, |(_, height)| height)
    }

    pub enum Scroll {
        Lines(isize),
        Pages(isize),
        Done,
    }

    /// Our own scrolling is only needed in our own window: shells have theirs.
    pub fn can_scroll() -> bool {
        let mut mode = 0;
        in_own_window() && unsafe { GetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), &mut mode) } != 0
    }

    /// Waits for a scroll key, the mouse wheel, or Enter.
    pub fn read_scroll() -> Scroll {
        unsafe {
            let input = GetStdHandle(STD_INPUT_HANDLE);
            let mut mode = 0;
            GetConsoleMode(input, &mut mode);
            let wheel = (mode | ENABLE_MOUSE_INPUT | ENABLE_EXTENDED_FLAGS) & !ENABLE_QUICK_EDIT_MODE;
            SetConsoleMode(input, wheel);
            let action = loop {
                let mut record: INPUT_RECORD = mem::zeroed();
                let mut read = 0;
                if ReadConsoleInputW(input, &mut record, 1, &mut read) == 0 {
                    break Scroll::Done;
                }
                if let Some(action) = scroll_action(&record) {
                    break action;
                }
            };
            SetConsoleMode(input, mode | ENABLE_EXTENDED_FLAGS);
            action
        }
    }

    unsafe fn scroll_action(record: &INPUT_RECORD) -> Option<Scroll> {
        unsafe {
            if record.EventType as u32 == MOUSE_EVENT {
                let mouse = record.Event.MouseEvent;
                let notches = (mouse.dwButtonState as i32 >> 16) as isize;
                return (mouse.dwEventFlags == MOUSE_WHEELED && notches != 0)
                    .then(|| Scroll::Lines(-3 * notches.signum()));
            }
            let key = record.Event.KeyEvent;
            if record.EventType as u32 != KEY_EVENT || key.bKeyDown == 0 {
                return None;
            }
            match key.wVirtualKeyCode {
                VK_UP => Some(Scroll::Lines(-1)),
                VK_DOWN => Some(Scroll::Lines(1)),
                VK_PRIOR => Some(Scroll::Pages(-1)),
                VK_NEXT => Some(Scroll::Pages(1)),
                VK_RETURN => Some(Scroll::Done),
                _ if key.uChar.UnicodeChar == '\r' as u16 => Some(Scroll::Done),
                _ => None,
            }
        }
    }

    static COMMAND_RUNNING: AtomicBool = AtomicBool::new(false);

    /// While a command runs, Ctrl+C stops only that command. Otherwise it quits the app.
    unsafe extern "system" fn on_ctrl(event: u32) -> i32 {
        (event == CTRL_C_EVENT && COMMAND_RUNNING.load(Ordering::SeqCst)) as i32
    }

    /// Runs a command directly in the window. Use it for interactive or colored tools.
    #[allow(dead_code)] // for your own options
    pub fn run_command(program: &str, args: &[&str]) -> ui::Result {
        ui::forget_screen();
        guarded(program, || Command::new(program).args(args).status().map(drop))
    }

    /// Runs a command and shows its output live, lined up with the banner.
    pub fn run_aligned(program: &str, args: &[&str]) -> ui::Result {
        guarded(program, || {
            let mut child = Command::new(program).args(args).stdout(Stdio::piped()).spawn()?;
            if let Some(stdout) = child.stdout.take() {
                let mut reader = BufReader::new(stdout);
                let mut line = Vec::new();
                while reader.read_until(b'\n', &mut line)? > 0 {
                    ui::line(decode(&line, unsafe { GetOEMCP() }).trim_end());
                    line.clear();
                }
            }
            child.wait().map(drop)
        })
    }

    fn guarded(program: &str, run: impl FnOnce() -> std::io::Result<()>) -> ui::Result {
        COMMAND_RUNNING.store(true, Ordering::SeqCst);
        let result = run();
        COMMAND_RUNNING.store(false, Ordering::SeqCst);
        result.map_err(|err| format!("could not run {program}: {err}").into())
    }

    /// Modern tools write UTF-8, Windows' own tools use the old `codepage`.
    fn decode(bytes: &[u8], codepage: u32) -> String {
        if let Ok(text) = std::str::from_utf8(bytes) {
            return text.to_string();
        }
        let mut wide = vec![0u16; bytes.len()];
        let len = unsafe {
            let (src, dst) = (bytes.as_ptr(), wide.as_mut_ptr());
            MultiByteToWideChar(codepage, 0, src, bytes.len() as i32, dst, wide.len() as i32)
        };
        String::from_utf16_lossy(&wide[..len.max(0) as usize])
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn accents_are_decoded() {
            assert_eq!(decode("requête".as_bytes(), 850), "requête");
            assert_eq!(decode(b"requ\x88te donn\x82es", 850), "requête données");
        }
    }
}

#[cfg(not(windows))]
compile_error!("MultiBatch-V2 only supports Windows");
