// PeekTodo - a Windows 11 Widgets-style todo panel.
// Toggle it with a customizable shortcut (Alt+W by default), count down
// to Lunar New Year (Tet) or any date, add and delete tasks. Written in
// Rust with plain Win32: one small exe, nothing else to install.
#![windows_subsystem = "windows"]

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, COLORREF, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT,
    WPARAM,
};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreateSolidBrush,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetStockObject, InvalidateRect,
    RoundRect, SelectObject, SetBkMode, SetTextColor, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
    DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, FONT_CHARSET, FONT_CLIP_PRECISION,
    FONT_OUTPUT_PRECISION, FONT_QUALITY, FW_BOLD, FW_NORMAL, HGDIOBJ, NULL_PEN, PAINTSTRUCT,
    SRCCOPY, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SetFocus, VK_CONTROL, VK_ESCAPE, VK_LWIN, VK_MENU, VK_RETURN, VK_RWIN,
    VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CallWindowProcW, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, FindWindowW, GetClientRect, GetCursorPos, GetMessageW, GetSystemMetrics,
    GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, KillTimer, LoadCursorW,
    PostMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetCursor, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowsHookExW, ShowWindow, TranslateMessage,
    UnhookWindowsHookEx, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GWLP_WNDPROC, HHOOK, HWND_TOPMOST,
    IDC_ARROW, IDC_HAND, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, MSLLHOOKSTRUCT, SM_CYSCREEN,
    SWP_NOACTIVATE, SWP_NOSIZE, SW_HIDE, SW_SHOW, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_APP, WM_COMMAND,
    WM_CTLCOLOREDIT, WM_DESTROY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_TIMER, WNDCLASSW, WS_CHILD,
    WS_CLIPCHILDREN, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

// ---------------------------------------------------------------- constants

const CLASS_NAME: PCWSTR = w!("PeekTodoWindow");
const WIDTH: i32 = 720;
const WM_TOGGLE: u32 = WM_APP + 1;
const WM_OUTSIDE_CLICK: u32 = WM_APP + 2;
const WM_CAPTURE_SHORTCUT: u32 = WM_APP + 3;
const WM_UPDATE_DONE: u32 = WM_APP + 4;

const MOD_CTRL: u32 = 1;
const MOD_ALT: u32 = 2;
const MOD_SHIFT: u32 = 4;
const MOD_WIN: u32 = 8;

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static SHORTCUT_MODS: AtomicU32 = AtomicU32::new(MOD_ALT);
static SHORTCUT_VK: AtomicU32 = AtomicU32::new(0x57); // W
static TRIGGER_DOWN: AtomicBool = AtomicBool::new(false);
static CAPTURING: AtomicBool = AtomicBool::new(false);
static ENTRY_PROC: AtomicIsize = AtomicIsize::new(0);

const TET_DATES: [(i32, u32, u32); 9] = [
    (2027, 2, 6),
    (2028, 1, 26),
    (2029, 2, 13),
    (2030, 2, 3),
    (2031, 1, 23),
    (2032, 2, 11),
    (2033, 1, 31),
    (2034, 2, 19),
    (2035, 2, 8),
];
const DEFAULT_COUNTDOWN_TEXT_EN: &str = "until Lunar New Year (Tet)";
const DEFAULT_COUNTDOWN_TEXT_VI: &str = "đến Tết Nguyên đán";

// ---------------------------------------------------------------- settings

#[derive(Clone, Copy, PartialEq, Eq)]
enum Language {
    En,
    Vi,
}

impl Language {
    fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Vi => "vi",
        }
    }
}

/// Every user-facing string, in one place so adding a language is easy.
struct Strings {
    placeholder: &'static str,
    days: &'static str,
    display_text: &'static str,
    target_date: &'static str,
    shortcut: &'static str,
    press_new_shortcut: &'static str,
    language: &'static str,
    auto_update: &'static str,
    on: &'static str,
    off: &'static str,
    check_updates: &'static str,
    checking: &'static str,
    up_to_date: &'static str,
    update_failed: &'static str,
    save: &'static str,
    reset_tet: &'static str,
    todo_title: &'static str,
    empty: &'static str,
    quit: &'static str,
    hide: &'static str,
    date_error: &'static str,
}

fn strings(language: Language) -> Strings {
    match language {
        Language::En => Strings {
            placeholder: "Add a task…",
            days: "days",
            display_text: "Display text:",
            target_date: "Target date (YYYY-MM-DD):",
            shortcut: "Toggle shortcut:",
            press_new_shortcut: "Press a new shortcut…",
            language: "Language:",
            auto_update: "Auto-update:",
            on: "On",
            off: "Off",
            check_updates: "Check for updates",
            checking: "Checking…",
            up_to_date: "You are up to date",
            update_failed: "Update check failed",
            save: "Save",
            reset_tet: "Reset to Tet",
            todo_title: "To do",
            empty: "Nothing here yet. Type above and press Enter.",
            quit: "Quit",
            hide: "Hide",
            date_error: "Date must be YYYY-MM-DD",
        },
        Language::Vi => Strings {
            placeholder: "Thêm việc cần làm…",
            days: "ngày",
            display_text: "Chữ hiển thị:",
            target_date: "Ngày đích (YYYY-MM-DD):",
            shortcut: "Phím tắt mở/đóng:",
            press_new_shortcut: "Bấm tổ hợp phím mới…",
            language: "Ngôn ngữ:",
            auto_update: "Tự động cập nhật:",
            on: "Bật",
            off: "Tắt",
            check_updates: "Kiểm tra cập nhật",
            checking: "Đang kiểm tra…",
            up_to_date: "Đã là bản mới nhất",
            update_failed: "Kiểm tra cập nhật thất bại",
            save: "Lưu",
            reset_tet: "Mặc định Tết",
            todo_title: "Việc cần làm",
            empty: "Chưa có việc nào. Gõ ở trên rồi Enter.",
            quit: "Thoát",
            hide: "Ẩn",
            date_error: "Ngày chưa đúng dạng YYYY-MM-DD",
        },
    }
}

#[derive(Clone)]
struct Settings {
    countdown_text: String,
    countdown_date: Option<(i32, u32, u32)>,
    shortcut_mods: u32,
    shortcut_vk: u32,
    language: Language,
    auto_update: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            countdown_text: DEFAULT_COUNTDOWN_TEXT_EN.to_string(),
            countdown_date: None,
            shortcut_mods: MOD_ALT,
            shortcut_vk: 0x57, // W
            language: Language::En,
            auto_update: true,
        }
    }
}

impl Settings {
    /// The built-in countdown label follows the UI language; a custom
    /// label typed by the user is shown exactly as written.
    fn display_countdown_text(&self) -> &str {
        if self.countdown_text == DEFAULT_COUNTDOWN_TEXT_EN
            || self.countdown_text == DEFAULT_COUNTDOWN_TEXT_VI
        {
            match self.language {
                Language::En => DEFAULT_COUNTDOWN_TEXT_EN,
                Language::Vi => DEFAULT_COUNTDOWN_TEXT_VI,
            }
        } else {
            &self.countdown_text
        }
    }
}

fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("PeekTodo")
}

fn load_settings() -> Settings {
    let mut settings = Settings::default();
    let mut seen_version = false;
    if let Ok(content) = std::fs::read_to_string(data_dir().join("settings.txt")) {
        for line in content.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key.trim() {
                    "countdown_text" if !value.trim().is_empty() => {
                        settings.countdown_text = value.trim().to_string();
                    }
                    "countdown_date" => {
                        settings.countdown_date = parse_date(value.trim());
                    }
                    "shortcut_mods" => {
                        if let Ok(v) = value.trim().parse() {
                            settings.shortcut_mods = v;
                        }
                    }
                    "shortcut_vk" => {
                        if let Ok(v) = value.trim().parse::<u32>() {
                            if v > 0 {
                                settings.shortcut_vk = v;
                            }
                        }
                    }
                    "language" => {
                        settings.language = if value.trim() == "vi" {
                            Language::Vi
                        } else {
                            Language::En
                        };
                    }
                    "auto_update" => {
                        settings.auto_update = value.trim() != "0";
                    }
                    "settings_version" => {
                        seen_version = true;
                    }
                    _ => {}
                }
            }
        }
        // Settings written by v1.0.0 predate the language option and the
        // Alt+W default shortcut; migrate them once.
        if !seen_version {
            settings.shortcut_mods = MOD_ALT;
            settings.shortcut_vk = 0x57;
        }
    }
    settings
}

fn save_settings(settings: &Settings) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let date = settings
        .countdown_date
        .map(|(y, m, d)| format!("{y:04}-{m:02}-{d:02}"))
        .unwrap_or_default();
    let content = format!(
        "settings_version=2\ncountdown_text={}\ncountdown_date={}\nshortcut_mods={}\nshortcut_vk={}\nlanguage={}\nauto_update={}\n",
        settings.countdown_text,
        date,
        settings.shortcut_mods,
        settings.shortcut_vk,
        settings.language.code(),
        if settings.auto_update { 1 } else { 0 }
    );
    let _ = std::fs::write(dir.join("settings.txt"), content);
}

fn load_todos() -> Vec<String> {
    if let Ok(content) = std::fs::read_to_string(data_dir().join("todos.txt")) {
        return content
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
    }
    // Migrate data from the old Python TodoWin build, if present.
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let old = PathBuf::from(appdata).join("TodoWin").join("todos.json");
        if let Ok(content) = std::fs::read_to_string(old) {
            let mut todos = Vec::new();
            let mut rest = content.as_str();
            while let Some(pos) = rest.find("\"text\"") {
                rest = &rest[pos + 6..];
                if let Some(start) = rest.find('"') {
                    let tail = &rest[start + 1..];
                    let mut text = String::new();
                    let mut chars = tail.chars();
                    while let Some(c) = chars.next() {
                        match c {
                            '"' => break,
                            '\\' => {
                                if let Some(next) = chars.next() {
                                    text.push(match next {
                                        'n' => '\n',
                                        't' => '\t',
                                        other => other,
                                    });
                                }
                            }
                            _ => text.push(c),
                        }
                    }
                    if !text.trim().is_empty() {
                        todos.push(text);
                    }
                    rest = tail;
                } else {
                    break;
                }
            }
            return todos;
        }
    }
    Vec::new()
}

fn save_todos(todos: &[String]) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("todos.txt"), todos.join("\n"));
}

// ---------------------------------------------------------------- dates

fn parse_date(text: &str) -> Option<(i32, u32, u32)> {
    let mut parts = text.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some((year, month, day))
}

/// Days since 1970-01-01 (Howard Hinnant civil-date algorithm).
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn next_tet(today: (i32, u32, u32)) -> (i32, u32, u32) {
    let today_days = days_from_civil(today.0, today.1, today.2);
    for date in TET_DATES {
        if days_from_civil(date.0, date.1, date.2) >= today_days {
            return date;
        }
    }
    *TET_DATES.last().unwrap()
}

struct Countdown {
    days: i64,
    hours: i64,
    minutes: i64,
    arrived: bool,
    target: (i32, u32, u32),
}

fn countdown(settings: &Settings) -> Countdown {
    let now = unsafe { GetLocalTime() };
    let today = (now.wYear as i32, now.wMonth as u32, now.wDay as u32);
    let target = settings.countdown_date.unwrap_or_else(|| next_tet(today));
    let day_diff =
        days_from_civil(target.0, target.1, target.2) - days_from_civil(today.0, today.1, today.2);
    if day_diff <= 0 {
        return Countdown {
            days: 0,
            hours: 0,
            minutes: 0,
            arrived: true,
            target,
        };
    }
    let minutes_left = day_diff * 24 * 60 - (now.wHour as i64 * 60 + now.wMinute as i64);
    Countdown {
        days: day_diff,
        hours: (minutes_left % (24 * 60)) / 60,
        minutes: minutes_left % 60,
        arrived: false,
        target,
    }
}

// ---------------------------------------------------------------- theme

struct Theme {
    bg: COLORREF,
    panel: COLORREF,
    card: COLORREF,
    footer: COLORREF,
    fg: COLORREF,
    muted: COLORREF,
    accent: COLORREF,
    countdown_bg: COLORREF,
    countdown_fg: COLORREF,
    countdown_sub: COLORREF,
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

fn theme(light: bool) -> Theme {
    if light {
        Theme {
            bg: rgb(0xf3, 0xf3, 0xf3),
            panel: rgb(0xff, 0xff, 0xff),
            card: rgb(0xff, 0xff, 0xff),
            footer: rgb(0xea, 0xea, 0xea),
            fg: rgb(0x1b, 0x1b, 0x1b),
            muted: rgb(0x60, 0x5e, 0x5c),
            accent: rgb(0x00, 0x67, 0xc0),
            countdown_bg: rgb(0xb3, 0x26, 0x1e),
            countdown_fg: rgb(0xff, 0xe0, 0x82),
            countdown_sub: rgb(0xff, 0xff, 0xff),
        }
    } else {
        Theme {
            bg: rgb(0x20, 0x20, 0x20),
            panel: rgb(0x2b, 0x2b, 0x2b),
            card: rgb(0x2e, 0x2e, 0x2e),
            footer: rgb(0x1a, 0x1a, 0x1a),
            fg: rgb(0xf3, 0xf3, 0xf3),
            muted: rgb(0x9a, 0x9a, 0x9a),
            accent: rgb(0x4c, 0xc2, 0xff),
            countdown_bg: rgb(0x7a, 0x1f, 0x1f),
            countdown_fg: rgb(0xff, 0xd9, 0x66),
            countdown_sub: rgb(0xf3, 0xd9, 0xd9),
        }
    }
}

fn system_light_theme() -> bool {
    unsafe {
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let result = RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        );
        result.is_ok() && value != 0
    }
}

// ---------------------------------------------------------------- state

struct State {
    hwnd: HWND,
    entry: HWND,
    edit_text: HWND,
    edit_date: HWND,
    todos: Vec<String>,
    settings: Settings,
    visible: bool,
    shown_tick: u64,
    scroll: i32,
    settings_open: bool,
    capturing: bool,
    light: bool,
    scale: f32,
    anim_x: i32,
    delete_rects: Vec<(RECT, usize)>,
    gear_rect: RECT,
    save_rect: RECT,
    default_rect: RECT,
    shortcut_rect: RECT,
    lang_en_rect: RECT,
    lang_vi_rect: RECT,
    auto_update_rect: RECT,
    update_rect: RECT,
    hide_rect: RECT,
    quit_rect: RECT,
    thumb_rect: RECT,
    track_rect: RECT,
    dragging_scroll: bool,
    drag_offset: i32,
    error_text: String,
}

static mut STATE: Option<Box<State>> = None;

fn state() -> &'static mut State {
    unsafe {
        (*std::ptr::addr_of_mut!(STATE))
            .as_mut()
            .expect("state not initialized")
    }
}

fn s(value: i32) -> i32 {
    (value as f32 * state().scale).round() as i32
}

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

fn in_rect(point: POINT, r: &RECT) -> bool {
    point.x >= r.left && point.x < r.right && point.y >= r.top && point.y < r.bottom
}

fn wide(text: &str) -> Vec<u16> {
    OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

// ---------------------------------------------------------------- layout

struct Layout {
    width: i32,
    height: i32,
    countdown: RECT,
    settings_panel: RECT,
    entry: RECT,
    header_y: i32,
    list: RECT,
    footer: RECT,
}

fn layout() -> Layout {
    let st = state();
    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(st.hwnd, &mut client);
    }
    let width = client.right;
    let height = client.bottom;
    let pad = s(24);
    let countdown = rect(pad, s(118), width - pad, s(222));
    let mut y = countdown.bottom + s(8);
    let settings_panel = if st.settings_open {
        let panel = rect(pad, y, width - pad, y + s(330));
        y = panel.bottom + s(8);
        panel
    } else {
        rect(0, 0, 0, 0)
    };
    let entry = rect(pad, y, width - pad, y + s(46));
    let header_y = entry.bottom + s(14);
    let footer = rect(0, height - s(54), width, height);
    let list = rect(pad, header_y + s(34), width - pad, footer.top - s(8));
    Layout {
        width,
        height,
        countdown,
        settings_panel,
        entry,
        header_y,
        list,
        footer,
    }
}

fn layout_controls() {
    let lay = layout();
    let st = state();
    unsafe {
        let _ = SetWindowPos(
            st.entry,
            None,
            lay.entry.left,
            lay.entry.top,
            lay.entry.right - lay.entry.left,
            lay.entry.bottom - lay.entry.top,
            SWP_NOACTIVATE,
        );
        if st.settings_open {
            let panel = lay.settings_panel;
            let edit_x = panel.left + s(190);
            let edit_w = panel.right - edit_x - s(16);
            let _ = SetWindowPos(
                st.edit_text,
                None,
                edit_x,
                panel.top + s(12),
                edit_w,
                s(34),
                SWP_NOACTIVATE,
            );
            let _ = SetWindowPos(
                st.edit_date,
                None,
                edit_x,
                panel.top + s(56),
                edit_w,
                s(34),
                SWP_NOACTIVATE,
            );
            let _ = ShowWindow(st.edit_text, SW_SHOW);
            let _ = ShowWindow(st.edit_date, SW_SHOW);
        } else {
            let _ = ShowWindow(st.edit_text, SW_HIDE);
            let _ = ShowWindow(st.edit_date, SW_HIDE);
        }
    }
}

fn invalidate() {
    unsafe {
        let _ = InvalidateRect(Some(state().hwnd), None, false);
    }
}

fn shortcut_name(mods: u32, vk: u32) -> String {
    let mut parts: Vec<String> = Vec::new();
    if mods & MOD_WIN != 0 {
        parts.push("Win".to_string());
    }
    if mods & MOD_CTRL != 0 {
        parts.push("Ctrl".to_string());
    }
    if mods & MOD_ALT != 0 {
        parts.push("Alt".to_string());
    }
    if mods & MOD_SHIFT != 0 {
        parts.push("Shift".to_string());
    }
    parts.push(key_name(vk));
    parts.join("+")
}

fn key_name(vk: u32) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x20 => "Space".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x1B => "Esc".to_string(),
        0x25 => "←".to_string(),
        0x26 => "↑".to_string(),
        0x27 => "→".to_string(),
        0x28 => "↓".to_string(),
        0x2D => "Insert".to_string(),
        0x2E => "Delete".to_string(),
        0x24 => "Home".to_string(),
        0x23 => "End".to_string(),
        0x21 => "PageUp".to_string(),
        0x22 => "PageDown".to_string(),
        0xC0 => "`".to_string(),
        0xBD => "-".to_string(),
        0xBB => "=".to_string(),
        0xDB => "[".to_string(),
        0xDD => "]".to_string(),
        0xDC => "\\".to_string(),
        0xBA => ";".to_string(),
        0xDE => "'".to_string(),
        0xBC => ",".to_string(),
        0xBE => ".".to_string(),
        0xBF => "/".to_string(),
        _ => format!("VK{vk:02X}"),
    }
}

// ---------------------------------------------------------------- painting

unsafe fn draw_text(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    text: &str,
    mut area: RECT,
    color: COLORREF,
    size: i32,
    bold: bool,
    flags: windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT,
) {
    let font = CreateFontW(
        -s(size),
        0,
        0,
        0,
        if bold {
            FW_BOLD.0 as i32
        } else {
            FW_NORMAL.0 as i32
        },
        0,
        0,
        0,
        FONT_CHARSET(1), // DEFAULT_CHARSET
        FONT_OUTPUT_PRECISION(0),
        FONT_CLIP_PRECISION(0),
        FONT_QUALITY(5), // CLEARTYPE_QUALITY
        0,
        w!("Segoe UI"),
    );
    let old_font = SelectObject(hdc, HGDIOBJ(font.0));
    SetTextColor(hdc, color);
    SetBkMode(hdc, TRANSPARENT);
    let mut text_wide = wide(text);
    // DrawTextW needs a slice without a trailing NUL.
    text_wide.pop();
    DrawTextW(hdc, &mut text_wide, &mut area, flags | DT_NOPREFIX);
    SelectObject(hdc, old_font);
    let _ = DeleteObject(HGDIOBJ(font.0));
}

unsafe fn fill_rounded(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    area: RECT,
    color: COLORREF,
    radius: i32,
) {
    let brush = CreateSolidBrush(color);
    let old_brush = SelectObject(hdc, HGDIOBJ(brush.0));
    let old_pen = SelectObject(hdc, GetStockObject(NULL_PEN));
    let _ = RoundRect(
        hdc,
        area.left,
        area.top,
        area.right,
        area.bottom,
        radius,
        radius,
    );
    SelectObject(hdc, old_brush);
    SelectObject(hdc, old_pen);
    let _ = DeleteObject(HGDIOBJ(brush.0));
}

unsafe fn fill_rect_color(hdc: windows::Win32::Graphics::Gdi::HDC, area: RECT, color: COLORREF) {
    let brush = CreateSolidBrush(color);
    FillRect(hdc, &area, brush);
    let _ = DeleteObject(HGDIOBJ(brush.0));
}

fn paint() {
    let st = state();
    let colors = theme(st.light);
    let lay = layout();
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(st.hwnd, &mut ps);
        let mem_dc = CreateCompatibleDC(Some(hdc));
        let bitmap = CreateCompatibleBitmap(hdc, lay.width, lay.height);
        let old_bitmap = SelectObject(mem_dc, HGDIOBJ(bitmap.0));
        fill_rect_color(mem_dc, rect(0, 0, lay.width, lay.height), colors.bg);

        let text = strings(st.settings.language);
        // Clock and date
        let now = GetLocalTime();
        let clock = format!("{:02}:{:02}", now.wHour, now.wMinute);
        draw_text(
            mem_dc,
            &clock,
            rect(s(24), s(14), s(300), s(74)),
            colors.fg,
            40,
            false,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let date_text = match st.settings.language {
            Language::En => {
                let weekdays = [
                    "Sunday",
                    "Monday",
                    "Tuesday",
                    "Wednesday",
                    "Thursday",
                    "Friday",
                    "Saturday",
                ];
                let months = [
                    "January",
                    "February",
                    "March",
                    "April",
                    "May",
                    "June",
                    "July",
                    "August",
                    "September",
                    "October",
                    "November",
                    "December",
                ];
                format!(
                    "{}, {} {}",
                    weekdays[now.wDayOfWeek as usize % 7],
                    months[(now.wMonth as usize - 1) % 12],
                    now.wDay
                )
            }
            Language::Vi => {
                let weekdays = [
                    "Chủ Nhật",
                    "Thứ Hai",
                    "Thứ Ba",
                    "Thứ Tư",
                    "Thứ Năm",
                    "Thứ Sáu",
                    "Thứ Bảy",
                ];
                format!(
                    "{}, {} tháng {}",
                    weekdays[now.wDayOfWeek as usize % 7],
                    now.wDay,
                    now.wMonth
                )
            }
        };
        draw_text(
            mem_dc,
            &date_text,
            rect(s(24), s(76), s(420), s(108)),
            colors.muted,
            15,
            false,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        // Countdown card
        fill_rounded(mem_dc, lay.countdown, colors.countdown_bg, s(16));
        let cd = countdown(&st.settings);
        draw_text(
            mem_dc,
            &cd.days.to_string(),
            rect(
                lay.countdown.left + s(20),
                lay.countdown.top + s(10),
                lay.countdown.left + s(150),
                lay.countdown.bottom - s(10),
            ),
            colors.countdown_fg,
            52,
            true,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        let text_x = lay.countdown.left + s(150);
        draw_text(
            mem_dc,
            text.days,
            rect(
                text_x,
                lay.countdown.top + s(14),
                lay.countdown.right - s(48),
                lay.countdown.top + s(48),
            ),
            colors.countdown_fg,
            19,
            true,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        draw_text(
            mem_dc,
            st.settings.display_countdown_text(),
            rect(
                text_x,
                lay.countdown.top + s(46),
                lay.countdown.right - s(48),
                lay.countdown.top + s(76),
            ),
            colors.countdown_sub,
            16,
            false,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        let sub = match (st.settings.language, cd.arrived) {
            (Language::En, true) => format!(
                "It is {:04}-{:02}-{:02} 🎉",
                cd.target.0, cd.target.1, cd.target.2
            ),
            (Language::En, false) => format!(
                "{}h {}m left · {:04}-{:02}-{:02}",
                cd.hours, cd.minutes, cd.target.0, cd.target.1, cd.target.2
            ),
            (Language::Vi, true) => format!(
                "Đã đến ngày {:02}/{:02}/{} 🎉",
                cd.target.2, cd.target.1, cd.target.0
            ),
            (Language::Vi, false) => format!(
                "còn {} giờ {} phút · {:02}/{:02}/{}",
                cd.hours, cd.minutes, cd.target.2, cd.target.1, cd.target.0
            ),
        };
        draw_text(
            mem_dc,
            &sub,
            rect(
                text_x,
                lay.countdown.top + s(74),
                lay.countdown.right - s(48),
                lay.countdown.bottom - s(10),
            ),
            colors.countdown_sub,
            13,
            false,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        st.gear_rect = rect(
            lay.countdown.right - s(46),
            lay.countdown.top + s(6),
            lay.countdown.right - s(6),
            lay.countdown.top + s(46),
        );
        draw_text(
            mem_dc,
            "⚙",
            st.gear_rect,
            colors.countdown_sub,
            20,
            false,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        // Settings panel
        if st.settings_open {
            let panel = lay.settings_panel;
            fill_rounded(mem_dc, panel, colors.panel, s(12));
            draw_text(
                mem_dc,
                text.display_text,
                rect(
                    panel.left + s(16),
                    panel.top + s(12),
                    panel.left + s(186),
                    panel.top + s(46),
                ),
                colors.fg,
                14,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            draw_text(
                mem_dc,
                text.target_date,
                rect(
                    panel.left + s(16),
                    panel.top + s(56),
                    panel.left + s(186),
                    panel.top + s(90),
                ),
                colors.fg,
                14,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            draw_text(
                mem_dc,
                text.shortcut,
                rect(
                    panel.left + s(16),
                    panel.top + s(100),
                    panel.left + s(186),
                    panel.top + s(134),
                ),
                colors.fg,
                14,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            st.shortcut_rect = rect(
                panel.left + s(190),
                panel.top + s(100),
                panel.left + s(390),
                panel.top + s(136),
            );
            fill_rounded(mem_dc, st.shortcut_rect, colors.bg, s(8));
            let shortcut_label = if st.capturing {
                text.press_new_shortcut.to_string()
            } else {
                shortcut_name(st.settings.shortcut_mods, st.settings.shortcut_vk)
            };
            draw_text(
                mem_dc,
                &shortcut_label,
                st.shortcut_rect,
                if st.capturing {
                    colors.accent
                } else {
                    colors.fg
                },
                14,
                true,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            // Language switch: English (default) / Vietnamese.
            draw_text(
                mem_dc,
                text.language,
                rect(
                    panel.left + s(16),
                    panel.top + s(144),
                    panel.left + s(186),
                    panel.top + s(178),
                ),
                colors.fg,
                14,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            st.lang_en_rect = rect(
                panel.left + s(190),
                panel.top + s(144),
                panel.left + s(300),
                panel.top + s(180),
            );
            st.lang_vi_rect = rect(
                panel.left + s(308),
                panel.top + s(144),
                panel.left + s(430),
                panel.top + s(180),
            );
            for (area, label, active) in [
                (
                    st.lang_en_rect,
                    "English",
                    st.settings.language == Language::En,
                ),
                (
                    st.lang_vi_rect,
                    "Tiếng Việt",
                    st.settings.language == Language::Vi,
                ),
            ] {
                fill_rounded(
                    mem_dc,
                    area,
                    if active { colors.accent } else { colors.bg },
                    s(8),
                );
                draw_text(
                    mem_dc,
                    label,
                    area,
                    if active {
                        rgb(0xff, 0xff, 0xff)
                    } else {
                        colors.fg
                    },
                    14,
                    active,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }
            // Auto-update toggle and status / action button.
            draw_text(
                mem_dc,
                text.auto_update,
                rect(
                    panel.left + s(16),
                    panel.top + s(188),
                    panel.left + s(186),
                    panel.top + s(222),
                ),
                colors.fg,
                14,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            st.auto_update_rect = rect(
                panel.left + s(190),
                panel.top + s(188),
                panel.left + s(300),
                panel.top + s(224),
            );
            fill_rounded(
                mem_dc,
                st.auto_update_rect,
                if st.settings.auto_update {
                    colors.accent
                } else {
                    colors.bg
                },
                s(8),
            );
            draw_text(
                mem_dc,
                if st.settings.auto_update {
                    text.on
                } else {
                    text.off
                },
                st.auto_update_rect,
                if st.settings.auto_update {
                    rgb(0xff, 0xff, 0xff)
                } else {
                    colors.fg
                },
                14,
                st.settings.auto_update,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            st.update_rect = rect(
                panel.left + s(308),
                panel.top + s(188),
                panel.right - s(16),
                panel.top + s(224),
            );
            let update_label = update_button_label(&text);
            fill_rounded(
                mem_dc,
                st.update_rect,
                if update_status() == UPDATE_READY {
                    colors.accent
                } else {
                    colors.bg
                },
                s(8),
            );
            draw_text(
                mem_dc,
                &update_label,
                st.update_rect,
                if update_status() == UPDATE_READY {
                    rgb(0xff, 0xff, 0xff)
                } else {
                    colors.fg
                },
                13,
                update_status() == UPDATE_READY,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            draw_text(
                mem_dc,
                &format!("PeekTodo v{}", env!("CARGO_PKG_VERSION")),
                rect(
                    panel.left + s(190),
                    panel.top + s(228),
                    panel.right - s(16),
                    panel.top + s(256),
                ),
                colors.muted,
                12,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            st.save_rect = rect(
                panel.left + s(16),
                panel.top + s(262),
                panel.left + s(110),
                panel.top + s(300),
            );
            fill_rounded(mem_dc, st.save_rect, colors.accent, s(8));
            draw_text(
                mem_dc,
                text.save,
                st.save_rect,
                rgb(0xff, 0xff, 0xff),
                14,
                true,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            st.default_rect = rect(
                panel.left + s(122),
                panel.top + s(262),
                panel.left + s(262),
                panel.top + s(300),
            );
            fill_rounded(mem_dc, st.default_rect, colors.bg, s(8));
            draw_text(
                mem_dc,
                text.reset_tet,
                st.default_rect,
                colors.fg,
                14,
                false,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            if !st.error_text.is_empty() {
                draw_text(
                    mem_dc,
                    &st.error_text.clone(),
                    rect(
                        panel.left + s(274),
                        panel.top + s(262),
                        panel.right - s(12),
                        panel.top + s(300),
                    ),
                    rgb(0xff, 0x6b, 0x6b),
                    13,
                    false,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
            }
        }

        // List heading
        draw_text(
            mem_dc,
            text.todo_title,
            rect(s(24), lay.header_y, s(300), lay.header_y + s(32)),
            colors.fg,
            17,
            true,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        if !st.todos.is_empty() {
            draw_text(
                mem_dc,
                &match st.settings.language {
                    Language::En => {
                        if st.todos.len() == 1 {
                            "1 item".to_string()
                        } else {
                            format!("{} items", st.todos.len())
                        }
                    }
                    Language::Vi => format!("{} việc", st.todos.len()),
                },
                rect(
                    lay.width - s(224),
                    lay.header_y,
                    lay.width - s(24),
                    lay.header_y + s(32),
                ),
                colors.muted,
                13,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
        }

        // Task list: full-width cards with only a delete button.
        st.delete_rects.clear();
        let row_h = s(58);
        let gap = s(6);
        let content_h = if st.todos.is_empty() {
            row_h
        } else {
            st.todos.len() as i32 * (row_h + gap) - gap
        };
        let viewport_h = lay.list.bottom - lay.list.top;
        let max_scroll = (content_h - viewport_h).max(0);
        st.scroll = st.scroll.clamp(0, max_scroll);
        if st.todos.is_empty() {
            draw_text(
                mem_dc,
                text.empty,
                rect(
                    lay.list.left,
                    lay.list.top,
                    lay.list.right,
                    lay.list.top + row_h,
                ),
                colors.muted,
                14,
                false,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
        }
        for (index, todo) in st.todos.iter().enumerate() {
            let top = lay.list.top + index as i32 * (row_h + gap) - st.scroll;
            let bottom = top + row_h;
            if bottom < lay.list.top || top > lay.list.bottom {
                continue;
            }
            let card = rect(lay.list.left, top, lay.list.right - s(18), bottom);
            fill_rounded(mem_dc, card, colors.card, s(10));
            draw_text(
                mem_dc,
                todo,
                rect(
                    card.left + s(16),
                    top + s(6),
                    card.right - s(56),
                    bottom - s(6),
                ),
                colors.fg,
                15,
                false,
                DT_LEFT | DT_VCENTER | DT_WORDBREAK | DT_END_ELLIPSIS,
            );
            let delete_rect = rect(
                card.right - s(48),
                top + s(9),
                card.right - s(8),
                bottom - s(9),
            );
            st.delete_rects.push((delete_rect, index));
            draw_text(
                mem_dc,
                "✕",
                delete_rect,
                colors.muted,
                14,
                false,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        }

        // Thin scrollbar, shown only when the list overflows.
        st.track_rect = rect(
            lay.list.right - s(10),
            lay.list.top,
            lay.list.right - s(2),
            lay.list.bottom,
        );
        st.thumb_rect = rect(0, 0, 0, 0);
        if max_scroll > 0 {
            let thumb_h = (viewport_h * viewport_h / content_h).max(s(40));
            let thumb_y = lay.list.top + (viewport_h - thumb_h) * st.scroll / max_scroll.max(1);
            st.thumb_rect = rect(
                lay.list.right - s(8),
                thumb_y,
                lay.list.right - s(4),
                thumb_y + thumb_h,
            );
            fill_rounded(mem_dc, st.thumb_rect, colors.muted, s(4));
        }

        // Footer
        fill_rect_color(mem_dc, lay.footer, colors.footer);
        let user = std::env::var("USERNAME").unwrap_or_default();
        draw_text(
            mem_dc,
            &format!("●  {user}"),
            rect(s(24), lay.footer.top, s(320), lay.footer.bottom),
            colors.fg,
            13,
            false,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        st.quit_rect = rect(
            lay.width - s(210),
            lay.footer.top + s(8),
            lay.width - s(150),
            lay.footer.bottom - s(8),
        );
        draw_text(
            mem_dc,
            text.quit,
            st.quit_rect,
            colors.muted,
            13,
            false,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        st.hide_rect = rect(
            lay.width - s(142),
            lay.footer.top + s(8),
            lay.width - s(16),
            lay.footer.bottom - s(8),
        );
        draw_text(
            mem_dc,
            &format!(
                "{}  ({})",
                text.hide,
                shortcut_name(st.settings.shortcut_mods, st.settings.shortcut_vk)
            ),
            st.hide_rect,
            colors.muted,
            13,
            false,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        let _ = BitBlt(
            hdc,
            0,
            0,
            lay.width,
            lay.height,
            Some(mem_dc),
            0,
            0,
            SRCCOPY,
        );
        SelectObject(mem_dc, old_bitmap);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(mem_dc);
        let _ = EndPaint(st.hwnd, &ps);
    }
}

// ---------------------------------------------------------------- actions

fn tick_count() -> u64 {
    unsafe { windows::Win32::System::SystemInformation::GetTickCount64() }
}

fn show_window() {
    let st = state();
    st.light = system_light_theme();
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    let width = s(WIDTH);
    let height = screen_h - s(64);
    st.visible = true;
    st.shown_tick = tick_count();
    st.anim_x = -width + s(8);
    unsafe {
        let _ = SetWindowPos(
            st.hwnd,
            Some(HWND_TOPMOST),
            st.anim_x,
            s(8),
            width,
            height,
            SWP_NOACTIVATE,
        );
        let _ = ShowWindow(st.hwnd, SW_SHOW);
        let _ = SetForegroundWindow(st.hwnd);
        let _ = SetFocus(Some(st.entry));
        let _ = SetTimer(Some(st.hwnd), 2, 15, None);
    }
    layout_controls();
    invalidate();
    maybe_check_for_updates();
}

fn hide_window() {
    let st = state();
    st.visible = false;
    st.capturing = false;
    CAPTURING.store(false, Ordering::SeqCst);
    unsafe {
        let _ = ShowWindow(st.hwnd, SW_HIDE);
    }
    maybe_auto_install_update();
}

/// Fully automatic upgrade: once a newer release is downloaded and
/// verified, install it silently as soon as the panel is hidden, then
/// relaunch in the background. Never interrupts the user mid-typing.
fn maybe_auto_install_update() {
    let st = state();
    if st.settings.auto_update && !st.visible && update_status() == UPDATE_READY {
        install_update_and_restart(true);
    }
}

fn toggle_window() {
    if state().visible {
        hide_window();
    } else {
        show_window();
    }
}

fn control_text(control: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(control);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = GetWindowTextW(control, &mut buf);
        String::from_utf16_lossy(&buf[..copied.max(0) as usize])
    }
}

fn set_control_text(control: HWND, text: &str) {
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(
            control,
            PCWSTR(wide(text).as_ptr()),
        );
    }
}

fn add_todo() {
    let st = state();
    let text = control_text(st.entry).trim().to_string();
    if text.is_empty() {
        return;
    }
    // New items go to the bottom of the list; scroll down to show them
    // (painting clamps the scroll offset to the actual maximum).
    st.todos.push(text);
    save_todos(&st.todos);
    st.scroll = i32::MAX / 2;
    set_control_text(st.entry, "");
    invalidate();
}

fn set_placeholder() {
    let st = state();
    let placeholder = wide(strings(st.settings.language).placeholder);
    unsafe {
        SendMessageW(
            st.entry,
            0x1501, // EM_SETCUEBANNER
            Some(WPARAM(1)),
            Some(LPARAM(placeholder.as_ptr() as isize)),
        );
    }
}

fn fill_settings_controls() {
    let st = state();
    let shown = st.settings.display_countdown_text().to_string();
    set_control_text(st.edit_text, &shown);
    let target = st.settings.countdown_date.unwrap_or_else(|| {
        let now = unsafe { GetLocalTime() };
        next_tet((now.wYear as i32, now.wMonth as u32, now.wDay as u32))
    });
    set_control_text(
        st.edit_date,
        &format!("{:04}-{:02}-{:02}", target.0, target.1, target.2),
    );
    st.error_text.clear();
}

fn save_countdown_settings() {
    let st = state();
    let text = control_text(st.edit_text).trim().to_string();
    let raw_date = control_text(st.edit_date).trim().to_string();
    match parse_date(&raw_date) {
        Some(date) => {
            st.settings.countdown_text = if text.is_empty() {
                match st.settings.language {
                    Language::En => DEFAULT_COUNTDOWN_TEXT_EN.to_string(),
                    Language::Vi => DEFAULT_COUNTDOWN_TEXT_VI.to_string(),
                }
            } else {
                text
            };
            st.settings.countdown_date = Some(date);
            save_settings(&st.settings);
            st.error_text.clear();
            st.settings_open = false;
            layout_controls();
            invalidate();
        }
        None => {
            st.error_text = strings(st.settings.language).date_error.to_string();
            invalidate();
        }
    }
}

fn reset_countdown_settings() {
    let st = state();
    st.settings.countdown_text = match st.settings.language {
        Language::En => DEFAULT_COUNTDOWN_TEXT_EN.to_string(),
        Language::Vi => DEFAULT_COUNTDOWN_TEXT_VI.to_string(),
    };
    st.settings.countdown_date = None;
    save_settings(&st.settings);
    fill_settings_controls();
    invalidate();
}

fn apply_shortcut(mods: u32, vk: u32) {
    let st = state();
    st.settings.shortcut_mods = mods;
    st.settings.shortcut_vk = vk;
    SHORTCUT_MODS.store(mods, Ordering::SeqCst);
    SHORTCUT_VK.store(vk, Ordering::SeqCst);
    save_settings(&st.settings);
}

// ---------------------------------------------------------------- updates
//
// Auto-update against GitHub Releases of fkitvn/peek-todo. On startup
// (when enabled), every 6 hours while running, and on demand from
// Settings, a background thread asks the GitHub API for the latest
// release, downloads PeekTodo.exe plus its .sha256 file with the
// curl.exe that ships with Windows, verifies the hash, and installs it
// silently once the panel is hidden (Settings can install immediately).
// Installing swaps the exe after this process exits, via a small .cmd
// helper in the data folder. The installed tag is remembered so the
// same release is never installed twice, even if the version compiled
// into the exe ever disagrees with its release tag.

const UPDATE_IDLE: u32 = 0;
const UPDATE_CHECKING: u32 = 1;
const UPDATE_UP_TO_DATE: u32 = 2;
const UPDATE_READY: u32 = 3;
const UPDATE_FAILED: u32 = 4;

static UPDATE_STATUS: AtomicU32 = AtomicU32::new(UPDATE_IDLE);
static UPDATE_VERSION: Mutex<String> = Mutex::new(String::new());
static UPDATE_PATH: Mutex<PathBuf> = Mutex::new(PathBuf::new());
static LAST_UPDATE_CHECK: AtomicU64 = AtomicU64::new(0);

fn update_status() -> u32 {
    UPDATE_STATUS.load(Ordering::SeqCst)
}

fn update_button_label(text: &Strings) -> String {
    match update_status() {
        UPDATE_CHECKING => text.checking.to_string(),
        UPDATE_UP_TO_DATE => text.up_to_date.to_string(),
        UPDATE_FAILED => text.update_failed.to_string(),
        UPDATE_READY => {
            let version = UPDATE_VERSION.lock().map(|v| v.clone()).unwrap_or_default();
            match state().settings.language {
                Language::En => format!("Restart to update to {version}"),
                Language::Vi => format!("Khởi động lại để cập nhật {version}"),
            }
        }
        _ => text.check_updates.to_string(),
    }
}

fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.trim().trim_start_matches('v').split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next().unwrap_or("0").parse().ok()?;
    let patch: u32 = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

/// Pull a `"key": "value"` string out of the GitHub API JSON without
/// pulling in a JSON dependency for two fields.
fn json_string<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let after_key = &json[json.find(&needle)? + needle.len()..];
    let after_colon = &after_key[after_key.find(':')? + 1..];
    let start = after_colon.find('"')? + 1;
    let rest = &after_colon[start..];
    Some(&rest[..rest.find('"')?])
}

/// Download URL of one release asset, found by its file name.
fn asset_url<'a>(json: &'a str, file_name: &str) -> Option<&'a str> {
    let needle = format!("\"name\": \"{file_name}\"");
    let asset = &json[json.find(&needle)?..];
    json_string(asset, "browser_download_url")
}

fn run_hidden(program: &str, args: &[&str]) -> Option<std::process::Output> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(program)
        .args(args)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output()
        .ok()
}

fn sha256_of_file(path: &Path) -> Option<String> {
    let output = run_hidden(
        "certutil",
        &["-hashfile", &path.to_string_lossy(), "SHA256"],
    )?;
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        let cleaned: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        if cleaned.len() == 64 && cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(cleaned.to_lowercase());
        }
    }
    None
}

fn maybe_check_for_updates() {
    // Re-check at most every 6 hours while the app keeps running, so a
    // long-lived instance still picks up new releases on its own.
    if !state().settings.auto_update {
        return;
    }
    let last = LAST_UPDATE_CHECK.load(Ordering::SeqCst);
    if last == 0 || tick_count().saturating_sub(last) > 6 * 60 * 60 * 1000 {
        check_for_updates();
    }
}

fn check_for_updates() {
    LAST_UPDATE_CHECK.store(tick_count(), Ordering::SeqCst);
    if UPDATE_STATUS
        .compare_exchange(
            UPDATE_IDLE,
            UPDATE_CHECKING,
            Ordering::SeqCst,
            Ordering::SeqCst,
        )
        .is_err()
        && UPDATE_STATUS
            .compare_exchange(
                UPDATE_FAILED,
                UPDATE_CHECKING,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_err()
        && UPDATE_STATUS
            .compare_exchange(
                UPDATE_UP_TO_DATE,
                UPDATE_CHECKING,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_err()
    {
        return; // already checking, or an update is ready to install
    }
    std::thread::spawn(|| {
        let status = download_latest_release().unwrap_or(UPDATE_FAILED);
        UPDATE_STATUS.store(status, Ordering::SeqCst);
        let hwnd = HWND(MAIN_HWND.load(Ordering::SeqCst) as *mut _);
        if !hwnd.0.is_null() {
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_UPDATE_DONE, WPARAM(0), LPARAM(0));
            }
        }
    });
}

fn download_latest_release() -> Option<u32> {
    let api = "https://api.github.com/repos/fkitvn/peek-todo/releases/latest";
    let output = run_hidden(
        "curl.exe",
        &[
            "-fsSL",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            concat!("User-Agent: PeekTodo/", env!("CARGO_PKG_VERSION")),
            api,
        ],
    )?;
    if !output.status.success() {
        return None;
    }
    let json = String::from_utf8_lossy(&output.stdout);
    let tag = json_string(&json, "tag_name")?.to_string();
    if !is_newer_version(&tag, env!("CARGO_PKG_VERSION")) {
        return Some(UPDATE_UP_TO_DATE);
    }
    // Never install the same release twice: if this tag was already
    // installed once, the running exe is that release even when its
    // compiled-in version says otherwise.
    let installed =
        std::fs::read_to_string(data_dir().join("update").join("installed-version.txt"))
            .unwrap_or_default();
    if installed.trim() == tag {
        return Some(UPDATE_UP_TO_DATE);
    }
    let exe_url = asset_url(&json, "PeekTodo.exe")?.to_string();
    let sha_url = asset_url(&json, "PeekTodo.exe.sha256")?.to_string();
    // Only ever download from this project's own GitHub releases.
    let prefix = "https://github.com/fkitvn/peek-todo/releases/download/";
    if !exe_url.starts_with(prefix) || !sha_url.starts_with(prefix) {
        return None;
    }
    let dir = data_dir().join("update");
    std::fs::create_dir_all(&dir).ok()?;
    let exe_path = dir.join(format!("PeekTodo-{tag}.exe"));
    let download = run_hidden(
        "curl.exe",
        &["-fsSL", "-o", &exe_path.to_string_lossy(), &exe_url],
    )?;
    if !download.status.success()
        || std::fs::metadata(&exe_path).map(|m| m.len()).unwrap_or(0) < 50_000
    {
        let _ = std::fs::remove_file(&exe_path);
        return None;
    }
    // Verify the download against the release's published SHA256.
    let sha_output = run_hidden("curl.exe", &["-fsSL", &sha_url])?;
    let sha_text = String::from_utf8_lossy(&sha_output.stdout);
    let expected = sha_text.split_whitespace().next()?.to_lowercase();
    if sha256_of_file(&exe_path).as_deref() != Some(expected.as_str()) {
        let _ = std::fs::remove_file(&exe_path);
        return None;
    }
    if let Ok(mut version) = UPDATE_VERSION.lock() {
        *version = tag;
    }
    if let Ok(mut path) = UPDATE_PATH.lock() {
        *path = exe_path;
    }
    Some(UPDATE_READY)
}

fn install_update_and_restart(start_hidden: bool) {
    let new_exe = match UPDATE_PATH.lock() {
        Ok(path) if !path.as_os_str().is_empty() => path.clone(),
        _ => return,
    };
    let current_exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return,
    };
    let script_path = data_dir().join("update").join("install-update.cmd");
    let script = format!(
        "@echo off\r\n\
         :wait\r\n\
         tasklist /FI \"PID eq {pid}\" | find \"{pid}\" >nul && (timeout /t 1 /nobreak >nul & goto wait)\r\n\
         copy /Y \"{new}\" \"{current}\" >nul && start \"\" \"{current}\"{hidden} && exit\r\n\
         start \"\" \"{new}\"{hidden}\r\n",
        hidden = if start_hidden { " --hidden" } else { "" },
        pid = std::process::id(),
        new = new_exe.display(),
        current = current_exe.display(),
    );
    if std::fs::write(&script_path, script).is_err() {
        return;
    }
    // Remember which release is being installed, so the relaunched
    // copy does not download and install it all over again.
    if let Ok(version) = UPDATE_VERSION.lock() {
        if !version.is_empty() {
            let _ = std::fs::write(
                data_dir().join("update").join("installed-version.txt"),
                version.as_str(),
            );
        }
    }
    use std::os::windows::process::CommandExt;
    let spawned = std::process::Command::new("cmd.exe")
        .args(["/C", &script_path.to_string_lossy()])
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn();
    if spawned.is_ok() {
        unsafe {
            let _ = DestroyWindow(state().hwnd);
        }
    }
}

// ---------------------------------------------------------------- hook

fn current_mods() -> u32 {
    unsafe {
        let mut mods = 0;
        if GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 {
            mods |= MOD_CTRL;
        }
        if GetAsyncKeyState(VK_MENU.0 as i32) < 0 {
            mods |= MOD_ALT;
        }
        if GetAsyncKeyState(VK_SHIFT.0 as i32) < 0 {
            mods |= MOD_SHIFT;
        }
        if GetAsyncKeyState(VK_LWIN.0 as i32) < 0 || GetAsyncKeyState(VK_RWIN.0 as i32) < 0 {
            mods |= MOD_WIN;
        }
        mods
    }
}

fn is_modifier_vk(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        if info.flags.0 & LLKHF_INJECTED.0 == 0 {
            let vk = info.vkCode;
            let is_down = wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN;
            let is_up = !is_down;
            let hwnd = HWND(MAIN_HWND.load(Ordering::SeqCst) as *mut _);
            if CAPTURING.load(Ordering::SeqCst) && is_down && !is_modifier_vk(vk) {
                let mods = current_mods();
                let _ = PostMessageW(
                    Some(hwnd),
                    WM_CAPTURE_SHORTCUT,
                    WPARAM(vk as usize),
                    LPARAM(mods as isize),
                );
                return LRESULT(1);
            }
            if vk == SHORTCUT_VK.load(Ordering::SeqCst) {
                if is_down {
                    if current_mods() == SHORTCUT_MODS.load(Ordering::SeqCst) {
                        if !TRIGGER_DOWN.swap(true, Ordering::SeqCst) {
                            let _ = PostMessageW(Some(hwnd), WM_TOGGLE, WPARAM(0), LPARAM(0));
                        }
                        return LRESULT(1); // Swallow the key so the stock Widgets panel stays closed.
                    }
                } else if is_up && TRIGGER_DOWN.swap(false, Ordering::SeqCst) {
                    return LRESULT(1);
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && (wparam.0 as u32 == WM_LBUTTONDOWN || wparam.0 as u32 == WM_RBUTTONDOWN) {
        let info = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        if info.flags & LLKHF_INJECTED.0 == 0 {
            let hwnd = HWND(MAIN_HWND.load(Ordering::SeqCst) as *mut _);
            let packed = ((info.pt.x as i64) << 32) | (info.pt.y as i64 & 0xffff_ffff);
            let _ = PostMessageW(
                Some(hwnd),
                WM_OUTSIDE_CLICK,
                WPARAM(0),
                LPARAM(packed as isize),
            );
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

// ---------------------------------------------------------------- window

unsafe extern "system" fn entry_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_KEYDOWN {
        match wparam.0 as u16 {
            x if x == VK_RETURN.0 => {
                let st = state();
                if hwnd == st.entry {
                    add_todo();
                } else {
                    save_countdown_settings();
                }
                return LRESULT(0);
            }
            x if x == VK_ESCAPE.0 => {
                hide_window();
                return LRESULT(0);
            }
            _ => {}
        }
    }
    let original: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
        std::mem::transmute(ENTRY_PROC.load(Ordering::SeqCst));
    CallWindowProcW(Some(original), hwnd, msg, wparam, lparam)
}

fn handle_click(point: POINT) {
    let st = state();
    if in_rect(point, &st.gear_rect) {
        st.settings_open = !st.settings_open;
        if st.settings_open {
            fill_settings_controls();
        }
        layout_controls();
        invalidate();
        return;
    }
    if st.settings_open {
        if in_rect(point, &st.shortcut_rect) {
            st.capturing = true;
            CAPTURING.store(true, Ordering::SeqCst);
            invalidate();
            return;
        }
        if in_rect(point, &st.save_rect) {
            save_countdown_settings();
            return;
        }
        if in_rect(point, &st.default_rect) {
            reset_countdown_settings();
            return;
        }
        if in_rect(point, &st.lang_en_rect) || in_rect(point, &st.lang_vi_rect) {
            st.settings.language = if in_rect(point, &st.lang_vi_rect) {
                Language::Vi
            } else {
                Language::En
            };
            save_settings(&st.settings);
            set_placeholder();
            fill_settings_controls();
            invalidate();
            return;
        }
        if in_rect(point, &st.auto_update_rect) {
            st.settings.auto_update = !st.settings.auto_update;
            save_settings(&st.settings);
            if st.settings.auto_update {
                check_for_updates();
            }
            invalidate();
            return;
        }
        if in_rect(point, &st.update_rect) {
            if update_status() == UPDATE_READY {
                install_update_and_restart(false);
            } else {
                check_for_updates();
            }
            invalidate();
            return;
        }
    }
    if in_rect(point, &st.hide_rect) {
        hide_window();
        return;
    }
    if in_rect(point, &st.quit_rect) {
        unsafe {
            let _ = DestroyWindow(st.hwnd);
        }
        return;
    }
    if st.thumb_rect.right > st.thumb_rect.left && in_rect(point, &st.thumb_rect) {
        st.dragging_scroll = true;
        st.drag_offset = point.y - st.thumb_rect.top;
        return;
    }
    let deletes = st.delete_rects.clone();
    for (area, index) in deletes {
        if in_rect(point, &area) {
            if index < st.todos.len() {
                st.todos.remove(index);
                save_todos(&st.todos);
                invalidate();
            }
            return;
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            paint();
            LRESULT(0)
        }
        WM_TOGGLE => {
            toggle_window();
            LRESULT(0)
        }
        WM_CAPTURE_SHORTCUT => {
            let vk = wparam.0 as u32;
            let mods = lparam.0 as u32;
            let st = state();
            st.capturing = false;
            CAPTURING.store(false, Ordering::SeqCst);
            if vk != VK_ESCAPE.0 as u32 {
                apply_shortcut(mods, vk);
            }
            invalidate();
            LRESULT(0)
        }
        WM_UPDATE_DONE => {
            invalidate();
            maybe_auto_install_update();
            LRESULT(0)
        }
        WM_OUTSIDE_CLICK => {
            let st = state();
            if st.visible && tick_count().saturating_sub(st.shown_tick) > 300 {
                let packed = lparam.0 as i64;
                let point = POINT {
                    x: (packed >> 32) as i32,
                    y: (packed & 0xffff_ffff) as i32,
                };
                let mut window_rect = RECT::default();
                let _ = GetWindowRect(hwnd, &mut window_rect);
                if !in_rect(point, &window_rect) {
                    hide_window();
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let point = POINT {
                x: (lparam.0 & 0xffff) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
            };
            handle_click(point);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            state().dragging_scroll = false;
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let st = state();
            let point = POINT {
                x: (lparam.0 & 0xffff) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
            };
            let clickable = in_rect(point, &st.gear_rect)
                || in_rect(point, &st.hide_rect)
                || in_rect(point, &st.quit_rect)
                || (st.settings_open
                    && (in_rect(point, &st.shortcut_rect)
                        || in_rect(point, &st.save_rect)
                        || in_rect(point, &st.default_rect)
                        || in_rect(point, &st.lang_en_rect)
                        || in_rect(point, &st.lang_vi_rect)
                        || in_rect(point, &st.auto_update_rect)
                        || in_rect(point, &st.update_rect)))
                || st.delete_rects.iter().any(|(area, _)| in_rect(point, area));
            if let Ok(cursor) = LoadCursorW(None, if clickable { IDC_HAND } else { IDC_ARROW }) {
                SetCursor(Some(cursor));
            }
            if st.dragging_scroll {
                let lay = layout();
                let row_h = s(58);
                let gap = s(6);
                let content_h = st.todos.len() as i32 * (row_h + gap);
                let viewport_h = lay.list.bottom - lay.list.top;
                let max_scroll = (content_h - viewport_h).max(0);
                let thumb_h = st.thumb_rect.bottom - st.thumb_rect.top;
                let travel = (viewport_h - thumb_h).max(1);
                let thumb_y = (point.y - st.drag_offset - lay.list.top).clamp(0, travel);
                st.scroll = thumb_y * max_scroll / travel;
                invalidate();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xffff) as i16 as i32;
            let st = state();
            st.scroll -= delta / 2;
            if st.scroll < 0 {
                st.scroll = 0;
            }
            invalidate();
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                hide_window();
                return LRESULT(0);
            }
            // Ctrl+Q quits for good.
            if wparam.0 == 0x51 && GetAsyncKeyState(VK_CONTROL.0 as i32) < 0 {
                let _ = DestroyWindow(hwnd);
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_TIMER => {
            let st = state();
            if wparam.0 == 2 {
                // Slide in from the left.
                let target = s(8);
                st.anim_x += ((target - st.anim_x) / 3).max(1);
                if st.anim_x >= target {
                    st.anim_x = target;
                    let _ = KillTimer(Some(hwnd), 2);
                }
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    st.anim_x,
                    s(8),
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            } else {
                // 1-second tick: also drives the 6-hour update re-check
                // while the panel stays hidden (the check itself is
                // gated, so calling it every tick is cheap).
                maybe_check_for_updates();
                if st.visible {
                    let light = system_light_theme();
                    if light != st.light {
                        st.light = light;
                        layout_controls();
                    }
                    invalidate();
                }
            }
            LRESULT(0)
        }
        WM_CTLCOLOREDIT => {
            let st = state();
            let colors = theme(st.light);
            let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as *mut _);
            SetTextColor(hdc, colors.fg);
            windows::Win32::Graphics::Gdi::SetBkColor(hdc, colors.panel);
            let brush = CreateSolidBrush(colors.panel);
            LRESULT(brush.0 as isize)
        }
        WM_COMMAND => DefWindowProcW(hwnd, msg, wparam, lparam),
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn create_edit(parent: HWND, instance: HINSTANCE) -> HWND {
    unsafe {
        CreateWindowExW(
            Default::default(),
            w!("EDIT"),
            None,
            WS_CHILD | WS_VISIBLE | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(0x0080), // ES_AUTOHSCROLL
            0,
            0,
            100,
            30,
            Some(parent),
            None,
            Some(instance),
            None,
        )
        .unwrap_or_default()
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance: HINSTANCE = GetModuleHandleW(None).unwrap().into();

        // Single instance: launching again toggles the running copy, then exits.
        let _mutex = CreateMutexW(None, false, w!("PeekTodoSingleInstance"));
        let already_running = GetLastError() == ERROR_ALREADY_EXISTS;
        if already_running {
            if let Ok(existing) = FindWindowW(CLASS_NAME, None) {
                let _ = PostMessageW(Some(existing), WM_TOGGLE, WPARAM(0), LPARAM(0));
            }
            return;
        }

        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance,
            lpszClassName: CLASS_NAME,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);

        let settings = load_settings();
        SHORTCUT_MODS.store(settings.shortcut_mods, Ordering::SeqCst);
        SHORTCUT_VK.store(settings.shortcut_vk, Ordering::SeqCst);

        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS_NAME,
            w!("PeekTodo"),
            WS_POPUP | WS_CLIPCHILDREN,
            8,
            8,
            WIDTH,
            800,
            None,
            None,
            Some(instance),
            None,
        )
        .unwrap_or_default();

        // Windows 11-style rounded corners.
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            std::mem::size_of_val(&corner) as u32,
        );

        let entry = create_edit(hwnd, instance);
        let edit_text = create_edit(hwnd, instance);
        let edit_date = create_edit(hwnd, instance);
        // Placeholder for the main entry.
        let placeholder = wide(strings(settings.language).placeholder);
        SendMessageW(
            entry,
            0x1501, // EM_SETCUEBANNER
            Some(WPARAM(1)),
            Some(LPARAM(placeholder.as_ptr() as isize)),
        );
        // Subclass the entries to catch Enter/Esc.
        let original = GetWindowLongPtrW(entry, GWLP_WNDPROC);
        ENTRY_PROC.store(original, Ordering::SeqCst);
        for control in [entry, edit_text, edit_date] {
            SetWindowLongPtrW(
                control,
                GWLP_WNDPROC,
                entry_proc as *const () as usize as isize,
            );
        }

        let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
        STATE = Some(Box::new(State {
            hwnd,
            entry,
            edit_text,
            edit_date,
            todos: load_todos(),
            settings,
            visible: false,
            shown_tick: 0,
            scroll: 0,
            settings_open: false,
            capturing: false,
            light: system_light_theme(),
            scale: if scale > 0.0 { scale } else { 1.0 },
            anim_x: 8,
            delete_rects: Vec::new(),
            gear_rect: RECT::default(),
            save_rect: RECT::default(),
            default_rect: RECT::default(),
            shortcut_rect: RECT::default(),
            lang_en_rect: RECT::default(),
            lang_vi_rect: RECT::default(),
            auto_update_rect: RECT::default(),
            update_rect: RECT::default(),
            hide_rect: RECT::default(),
            quit_rect: RECT::default(),
            thumb_rect: RECT::default(),
            track_rect: RECT::default(),
            dragging_scroll: false,
            drag_offset: 0,
            error_text: String::new(),
        }));
        MAIN_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

        let keyboard_hook_handle: HHOOK =
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), Some(instance), 0)
                .expect("could not install the keyboard hook");
        let mouse_hook_handle: HHOOK =
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), Some(instance), 0)
                .expect("could not install the mouse hook");

        let _ = SetTimer(Some(hwnd), 1, 1000, None);
        if state().settings.auto_update {
            check_for_updates();
        }
        if !std::env::args().any(|arg| arg == "--hidden") {
            show_window();
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = UnhookWindowsHookEx(keyboard_hook_handle);
        let _ = UnhookWindowsHookEx(mouse_hook_handle);
        let _ = CW_USEDEFAULT;
        let _ = GetCursorPos(&mut POINT::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison() {
        assert!(is_newer_version("v1.1.0", "1.0.0"));
        assert!(is_newer_version("v1.0.1", "1.0.0"));
        assert!(!is_newer_version("v1.0.0", "1.0.0"));
        assert!(!is_newer_version("v0.9.9", "1.0.0"));
        assert!(!is_newer_version("not-a-version", "1.0.0"));
    }

    #[test]
    fn release_json_parsing() {
        let json = r#"{"tag_name": "v1.2.3", "assets": [
            {"name": "PeekTodo.exe", "browser_download_url": "https://github.com/fkitvn/peek-todo/releases/download/v1.2.3/PeekTodo.exe"},
            {"name": "PeekTodo.exe.sha256", "browser_download_url": "https://github.com/fkitvn/peek-todo/releases/download/v1.2.3/PeekTodo.exe.sha256"}
        ]}"#;
        assert_eq!(json_string(json, "tag_name"), Some("v1.2.3"));
        assert!(asset_url(json, "PeekTodo.exe")
            .unwrap()
            .ends_with("/PeekTodo.exe"));
        assert!(asset_url(json, "PeekTodo.exe.sha256")
            .unwrap()
            .ends_with(".sha256"));
        assert_eq!(asset_url(json, "missing.zip"), None);
    }

    #[test]
    fn date_math() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(parse_date("2027-02-06"), Some((2027, 2, 6)));
        assert_eq!(parse_date("06/02/2027"), None);
    }
}
