//! The icon in the tray, its menu, and the few Windows settings Swell reads.

use crate::draw::Gfx;
use crate::install;
use crate::update;
use std::sync::OnceLock;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const NIN_SELECT: u32 = WM_USER;
pub const NIN_KEYSELECT: u32 = WM_USER + 1;
const NIN_BALLOONUSERCLICK: u32 = WM_USER + 5;
/// The number of the icon. Swell has only one.
const ICON: u32 = 1;
const THEME: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
/// Where Windows keeps which of them were turned off.
const APPROVED: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
pub const MINE: PCWSTR = if cfg!(debug_assertions) { w!(r"Software\Swell Dev") } else { w!(r"Software\Swell") };

/// Windows sends this when the taskbar starts again, and then every icon must be added again.
pub fn taskbar_restarted() -> u32 {
    static ID: OnceLock<u32> = OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

/// What someone did with the icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// With the place of the icon, if it is known.
    Open(Option<(i32, i32)>),
    /// With the place where the menu should open, if it is known. The mouse can be anywhere when a key asks for it.
    Menu(Option<(i32, i32)>),
    Mute,
    Message,
}

/// Reads what the taskbar says about the icon. Swell asks for the newer way of saying it, but some taskbars agree and still
/// use the old one, such as Smooth on Windows 10. The newer way has the number of the icon beside the event. The old one has
/// only the event, and knows no more than the buttons of the mouse.
pub fn heard(w: usize, l: isize) -> Option<Heard> {
    let (event, icon) = (l as u32 & 0xFFFF, l as u32 >> 16);
    let newer = icon == ICON;
    let (x, y) = ((w & 0xFFFF) as i16 as i32, (w >> 16 & 0xFFFF) as i16 as i32);
    let at = (x != 0 || y != 0).then_some((x, y));
    match event {
        NIN_SELECT | NIN_KEYSELECT if newer => Some(Heard::Open(at)),
        WM_CONTEXTMENU if newer => Some(Heard::Menu(at)),
        WM_LBUTTONUP | NIN_KEYSELECT if !newer => Some(Heard::Open(None)),
        WM_RBUTTONUP if !newer => Some(Heard::Menu(None)),
        WM_MBUTTONUP => Some(Heard::Mute),
        NIN_BALLOONUSERCLICK => Some(Heard::Message),
        _ => None,
    }
}

/// The timer that adds the icon again.
pub const AGAIN: usize = 1;

/// As the screen with the taskbar needs it. What Windows says without a screen stays as it was when Swell started.
fn icon_size() -> u32 {
    unsafe {
        let dpi = FindWindowW(w!("Shell_TrayWnd"), None).map_or(0, |bar| GetDpiForWindow(bar));
        let size = if dpi > 0 { GetSystemMetricsForDpi(SM_CXSMICON, dpi) } else { GetSystemMetrics(SM_CXSMICON) };
        size.max(16) as u32
    }
}

/// No volume is this step.
const NOTHING: (i32, String) = (-2, String::new());

pub struct Tray {
    window: HWND,
    message: u32,
    added: bool,
    icon: HICON,
    shown: (i32, String),
}

impl Tray {
    pub fn new(window: HWND, message: u32) -> Self {
        dark_menus();
        Self { window, message, added: false, icon: HICON::default(), shown: NOTHING }
    }

    pub fn forget(&mut self) {
        self.shown = NOTHING;
    }

    pub fn add_again(&mut self) {
        self.added = false;
        self.forget();
    }

    /// Without a volume it shows that nothing is heard.
    pub fn set(&mut self, gfx: &Gfx, volume: Option<f32>, text: &str) -> Result<()> {
        let step = volume.map_or(-1, |v| (v * 100.).round() as i32);
        if self.shown.0 == step && self.shown.1 == text {
            return Ok(());
        }
        unsafe {
            if self.shown.0 != step {
                let size = icon_size();
                let icon = to_icon(&gfx.tray_picture(volume, size)?, size as i32)?;
                let old = std::mem::replace(&mut self.icon, icon);
                self.send(text);
                let _ = DestroyIcon(old);
            } else {
                self.send(text);
            }
        }
        if self.added {
            self.shown = (step, text.into());
        } else {
            // The taskbar may be too busy to answer, such as right after signing in.
            unsafe {
                SetTimer(Some(self.window), AGAIN, 2000, None);
            }
        }
        Ok(())
    }

    /// A short message next to the icon.
    pub fn say(&self, title: &str, text: &str) {
        let mut data = self.about();
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_NONE | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME;
        for (to, from) in data.szInfoTitle.iter_mut().take(63).zip(title.encode_utf16()) {
            *to = from;
        }
        for (to, from) in data.szInfo.iter_mut().take(255).zip(text.encode_utf16()) {
            *to = from;
        }
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    fn about(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: ICON,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: self.message,
            hIcon: self.icon,
            ..Default::default()
        }
    }

    unsafe fn send(&mut self, text: &str) {
        let mut data = self.about();
        for (to, from) in data.szTip.iter_mut().take(127).zip(text.encode_utf16()) {
            *to = from;
        }
        unsafe {
            if self.added && Shell_NotifyIconW(NIM_MODIFY, &data).as_bool() {
                return;
            }
            self.added = Shell_NotifyIconW(NIM_ADD, &data).as_bool();
            if !self.added {
                // It may still have the icon from before, and then it takes no second one.
                let _ = Shell_NotifyIconW(NIM_DELETE, &data);
                self.added = Shell_NotifyIconW(NIM_ADD, &data).as_bool();
            }
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.about());
            let _ = DestroyIcon(self.icon);
        }
    }
}

unsafe fn to_icon(pixels: &[u8], size: i32) -> Result<HICON> {
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let color = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u8, pixels.len());
        let mask = CreateBitmap(size, size, 1, 1, None);
        let icon = CreateIconIndirect(&ICONINFO { fIcon: true.into(), hbmMask: mask, hbmColor: color, ..Default::default() });
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    None,
    Open,
    Mixer,
    Sound,
    Settings,
    Install,
    Look,
    Update,
    New,
    Quit,
}

pub fn menu(window: HWND, at: Option<(i32, i32)>) -> Pick {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return Pick::None };
        let offer = update::offered();
        let _ = AppendMenuW(menu, MF_STRING, 1, w!("Open Swell"));
        let _ = AppendMenuW(menu, MF_STRING, 4, w!("Settings"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 2, w!("Windows volume mixer"));
        let _ = AppendMenuW(menu, MF_STRING, 3, w!("Windows sound settings"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        match offer {
            Some(version) => {
                let (text, how) = if update::busy() { ("Updating to", MF_GRAYED) } else { ("Update to", MF_ENABLED) };
                let _ = AppendMenuW(menu, MF_STRING | how, 8, &HSTRING::from(format!("{text} Swell {version}")));
            }
            None => {
                let _ = AppendMenuW(menu, MF_STRING, 10, w!("Look for updates now"));
            }
        }
        let _ = AppendMenuW(menu, MF_STRING, 9, w!("What changed"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        if !install::installed() {
            let _ = AppendMenuW(menu, MF_STRING, 12, w!("Install on this computer"));
        }
        let _ = AppendMenuW(menu, MF_STRING, 6, w!("Quit Swell"));
        let mut mouse = POINT::default();
        let _ = GetCursorPos(&mut mouse);
        let (x, y) = at.unwrap_or((mouse.x, mouse.y));
        // Without this the menu stays open when you click elsewhere.
        let _ = SetForegroundWindow(window);
        let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON, x, y, None, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        match picked.0 {
            1 => Pick::Open,
            2 => Pick::Mixer,
            3 => Pick::Sound,
            4 => Pick::Settings,
            6 => Pick::Quit,
            8 => Pick::Update,
            9 => Pick::New,
            10 => Pick::Look,
            12 => Pick::Install,
            _ => Pick::None,
        }
    }
}

pub fn number(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let (mut value, mut size) = (0u32, 4u32);
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some(&mut value as *mut _ as _), Some(&mut size))
    };
    (read == ERROR_SUCCESS).then_some(value)
}

pub fn set_number(name: PCWSTR, to: u32) {
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, MINE, name, REG_DWORD.0, Some(&to as *const _ as _), 4);
    }
}

/// On unless it was turned off in the settings.
pub fn remembers() -> bool {
    number(MINE, w!("Remember")) != Some(0)
}

/// On unless it was turned off in the settings.
pub fn looks_for_updates() -> bool {
    number(MINE, w!("Updates")) != Some(0)
}

/// What is known about a version from an earlier start.
pub fn version(name: &str) -> Option<u32> {
    number(MINE, PCWSTR(HSTRING::from(name).as_ptr()))
}

pub fn set_version(name: &str, to: u32) {
    set_number(PCWSTR(HSTRING::from(name).as_ptr()), to);
}

pub fn light_apps() -> bool {
    number(THEME, w!("AppsUseLightTheme")) == Some(1)
}

pub fn see_through() -> bool {
    number(THEME, w!("EnableTransparency")) != Some(0)
}

/// The Windows accent colour as red, green, blue.
pub fn accent() -> Option<u32> {
    let c = number(w!(r"Software\Microsoft\Windows\DWM"), w!("AccentColor"))?;
    Some((c & 0xFF) << 16 | (c & 0xFF00) | (c >> 16 & 0xFF))
}

fn command() -> String {
    std::env::current_exe().map(|p| format!("\"{}\"", p.display())).unwrap_or_default()
}

pub fn started_before() -> bool {
    number(MINE, w!("Started")) == Some(1)
}

/// True the first time Swell ever runs here. From then on it starts with Windows, until that is turned off.
pub fn first_start() -> bool {
    // Copies that are being worked on stay out of the way.
    if cfg!(debug_assertions) {
        return false;
    }
    if started_before() {
        // Swell was moved: the old place is empty, so Windows would start nothing.
        if entry().is_some_and(|e| e != command() && !std::path::Path::new(e.trim_matches('"')).exists()) {
            write_entry();
        }
        return false;
    }
    set_number(w!("Started"), 1);
    start_with_windows(true);
    true
}

pub fn starts_with_windows() -> bool {
    entry().is_some_and(|e| e == command()) && !turned_off()
}

/// Whether it was turned off in Task Manager or in the settings of Windows. An odd first byte says so.
fn turned_off() -> bool {
    let (mut bytes, mut size) = ([0u8; 12], 12u32);
    let to = Some(bytes.as_mut_ptr() as _);
    let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, APPROVED, w!("Swell"), RRF_RT_REG_BINARY, None, to, Some(&mut size)) };
    read == ERROR_SUCCESS && bytes[0] & 1 == 1
}

/// What Windows starts for Swell when you sign in.
fn entry() -> Option<String> {
    let mut text = [0u16; 1024];
    let mut size = size_of_val(&text) as u32;
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN, w!("Swell"), RRF_RT_REG_SZ, None, Some(text.as_mut_ptr() as _), Some(&mut size))
    };
    (read == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&text[..size as usize / 2]).trim_end_matches('\0').to_string())
}

pub fn start_with_windows(on: bool) {
    unsafe {
        if on {
            write_entry();
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, APPROVED, w!("Swell"));
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Swell"));
        }
    }
}

/// If Swell starts with Windows, let it be this copy from now on.
pub fn start_from(exe: &std::path::Path) {
    if entry().is_some() {
        write_entry_of(&format!("\"{}\"", exe.display()));
    }
}

/// Everything Swell keeps in the registry.
pub fn forget_all() {
    start_with_windows(false);
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, APPROVED, w!("Swell"));
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, MINE);
    }
}

fn write_entry() {
    write_entry_of(&command());
}

fn write_entry_of(command: &str) {
    let text = HSTRING::from(command);
    let size = (text.len() as u32 + 1) * 2;
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, w!("Swell"), REG_SZ.0, Some(text.as_ptr() as _), size);
    }
}

pub fn windows_11() -> bool {
    let mut text = [0u16; 16];
    let mut size = size_of_val(&text) as u32;
    let key = w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion");
    let read = unsafe {
        let to = Some(text.as_mut_ptr() as _);
        RegGetValueW(HKEY_LOCAL_MACHINE, key, w!("CurrentBuildNumber"), RRF_RT_REG_SZ, None, to, Some(&mut size))
    };
    read == ERROR_SUCCESS && is_11(&String::from_utf16_lossy(&text))
}

/// Windows 11 began with build 22000.
fn is_11(build: &str) -> bool {
    build.trim_end_matches('\0').parse().is_ok_and(|b: u32| b >= 22000)
}

/// Lets the menu follow the dark theme. Windows has this only by number.
fn dark_menus() {
    unsafe {
        if let Ok(library) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
            && let Some(set) = GetProcAddress(library, PCSTR(135 as _))
        {
            let set: extern "system" fn(i32) -> i32 = std::mem::transmute(set);
            set(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_tells_windows_10_from_11() {
        assert!(!is_11("19045\0\0"));
        assert!(is_11("22000\0"));
        assert!(!is_11(""));
    }

    #[test]
    fn a_click_is_heard_in_both_ways() {
        let newer = |event: u32| heard(868 << 16 | 605, (ICON << 16 | event) as isize);
        let old = |event: u32| heard(ICON as usize, event as isize);
        // One click is told in several events, and only one of them may count.
        let left = [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT];
        let right = [WM_MOUSEMOVE, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU];
        assert_eq!(left.into_iter().filter_map(newer).collect::<Vec<_>>(), [Heard::Open(Some((605, 868)))]);
        assert_eq!(left.into_iter().filter_map(old).collect::<Vec<_>>(), [Heard::Open(None)]);
        assert_eq!(right.into_iter().filter_map(newer).collect::<Vec<_>>(), [Heard::Menu(Some((605, 868)))]);
        assert_eq!(right.into_iter().filter_map(old).collect::<Vec<_>>(), [Heard::Menu(None)]);
        for way in [&newer as &dyn Fn(u32) -> _, &old] {
            assert_eq!(way(WM_MBUTTONUP), Some(Heard::Mute));
            assert_eq!(way(NIN_BALLOONUSERCLICK), Some(Heard::Message));
        }
        // A screen to the left of the first one.
        assert_eq!(heard(0x0010_FFF0, (ICON << 16 | NIN_SELECT) as isize), Some(Heard::Open(Some((-16, 16)))));
    }
}
