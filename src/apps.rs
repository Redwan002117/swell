//! Which program a sound belongs to, and its real name and icon.

use std::path::Path;
use std::sync::Arc;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::*;

pub const SYSTEM: &str = "system";
const ICON: i32 = 64;

/// Straight from Windows: blue, green, red, alpha, with the colours already multiplied by alpha.
pub struct Icon {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub struct Who {
    path: String,
    /// The name Windows gives to apps from the Store.
    store_id: Option<String>,
}

pub fn who(pid: u32) -> Who {
    let mut pid = pid;
    let mut me = read(pid);
    // Apps built on Edge's web view play sound from a helper program: show the app that owns it.
    for _ in 0..6 {
        if !is_web_view(&me.path) {
            break;
        }
        let Some(parent) = parent_of(pid) else { break };
        let owner = read(parent);
        if owner.path.is_empty() {
            break;
        }
        (pid, me) = (parent, owner);
    }
    me
}

/// The program in front. Windows puts apps from the Store into a frame that belongs to a helper, so look inside that.
pub fn in_front() -> u32 {
    unsafe extern "system" fn inside(window: HWND, found: LPARAM) -> BOOL {
        unsafe {
            let (frame, app) = &mut *(found.0 as *mut (u32, u32));
            let mut pid = 0;
            GetWindowThreadProcessId(window, Some(&mut pid));
            if pid != 0 && pid != *frame {
                *app = pid;
            }
            BOOL::from(*app == 0)
        }
    }
    unsafe {
        let window = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        if !stem(&path_of(pid)).eq_ignore_ascii_case("ApplicationFrameHost") {
            return pid;
        }
        let mut found = (pid, 0u32);
        let _ = EnumChildWindows(Some(window), Some(inside), LPARAM(&mut found as *mut _ as isize));
        if found.1 == 0 { pid } else { found.1 }
    }
}

/// Where that program is, or nothing if Windows doesn't say.
pub fn path_of(pid: u32) -> String {
    read(pid).path
}

fn is_web_view(path: &str) -> bool {
    stem(path).eq_ignore_ascii_case("msedgewebview2")
}

fn stem(path: &str) -> String {
    Path::new(path).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn read(pid: u32) -> Who {
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return Who { path: String::new(), store_id: None };
        };
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let path = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut size)
            .map(|_| String::from_utf16_lossy(&buffer[..size as usize]))
            .unwrap_or_default();
        let store_id = store_id(process);
        let _ = CloseHandle(process);
        Who { path, store_id }
    }
}

unsafe fn store_id(process: HANDLE) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut size = buffer.len() as u32;
    let result = unsafe { GetApplicationUserModelId(process, &mut size, Some(PWSTR(buffer.as_mut_ptr()))) };
    (result.0 == 0 && size > 1).then(|| String::from_utf16_lossy(&buffer[..size as usize - 1]))
}

fn parent_of(pid: u32) -> Option<u32> {
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut found = None;
        let mut more = Process32FirstW(all, &mut entry).is_ok();
        while more {
            if entry.th32ProcessID == pid {
                found = Some(entry.th32ParentProcessID);
                break;
            }
            more = Process32NextW(all, &mut entry).is_ok();
        }
        let _ = CloseHandle(all);
        found
    }
}

impl Who {
    pub fn alive(&self) -> bool {
        !self.path.is_empty()
    }

    pub fn key(&self) -> String {
        self.store_id.clone().unwrap_or_else(|| self.path.to_lowercase())
    }

    pub fn look(&self) -> (String, Option<Arc<Icon>>) {
        if let Some(id) = &self.store_id
            && let Ok(item) = shell_item(&format!(r"shell:AppsFolder\{id}"))
            && let Some(name) = display_name(&item)
        {
            return (name, icon(&item));
        }
        let name = description(&self.path).unwrap_or_else(|| tidy(&stem(&self.path)));
        (name, shell_item(&self.path).ok().and_then(|item| icon(&item)))
    }
}

pub fn system_look() -> (String, Option<Arc<Icon>>) {
    ("System sounds".into(), None)
}

/// "my-player" becomes "My player".
fn tidy(name: &str) -> String {
    let name = name.replace(['_', '-'], " ");
    let mut letters = name.chars();
    letters.next().map(|c| c.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

fn shell_item(name: &str) -> Result<IShellItem> {
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(name), None) }
}

fn display_name(item: &IShellItem) -> Option<String> {
    unsafe {
        let raw = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let name = raw.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(raw.0 as _));
        name.filter(|n| !n.is_empty())
    }
}

/// The program's own name for itself, as in Task Manager.
fn description(path: &str) -> Option<String> {
    let path = HSTRING::from(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, data.as_mut_ptr() as _).ok()?;
        let query = |what: &str| {
            let mut at = std::ptr::null_mut();
            let mut length = 0;
            VerQueryValueW(data.as_ptr() as _, &HSTRING::from(what), &mut at, &mut length)
                .as_bool()
                .then_some((at, length))
                .filter(|(_, length)| *length > 0)
        };
        let (at, length) = query(r"\VarFileInfo\Translation")?;
        if length < 4 {
            return None;
        }
        let codes = std::slice::from_raw_parts(at as *const u16, 2);
        let (at, length) = query(&format!(r"\StringFileInfo\{:04x}{:04x}\FileDescription", codes[0], codes[1]))?;
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(at as *const u16, length as usize));
        let text = text.trim_end_matches('\0').trim().to_string();
        (!text.is_empty()).then_some(text)
    }
}

fn icon(item: &IShellItem) -> Option<Arc<Icon>> {
    unsafe {
        let images: IShellItemImageFactory = item.cast().ok()?;
        let bitmap = images.GetImage(SIZE { cx: ICON, cy: ICON }, SIIGBF_ICONONLY).ok()?;
        let icon = pixels(bitmap);
        let _ = DeleteObject(bitmap.into());
        icon.map(Arc::new)
    }
}

unsafe fn pixels(bitmap: HBITMAP) -> Option<Icon> {
    unsafe {
        let mut about = BITMAP::default();
        GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some(&mut about as *mut _ as _));
        let (width, height) = (about.bmWidth, about.bmHeight.abs());
        if width <= 0 || height <= 0 {
            return None;
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0u8; (width * height * 4) as usize];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(dc, bitmap, 0, height as u32, Some(pixels.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        if lines == 0 {
            return None;
        }
        // Very old icons come without alpha.
        if pixels.chunks_exact(4).all(|p| p[3] == 0) {
            pixels.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        }
        Some(Icon { width: width as u32, height: height as u32, pixels })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_readable() {
        assert_eq!(tidy("my-player"), "My player");
        assert_eq!(tidy(""), "");
        assert_eq!(stem(r"C:\Apps\Music.Player.exe"), "Music.Player");
    }

    #[test]
    fn web_view_helpers_are_recognised() {
        assert!(is_web_view(r"C:\Program Files\EdgeWebView\msedgewebview2.exe"));
        assert!(!is_web_view(r"C:\Program Files\Edge\msedge.exe"));
    }
}
