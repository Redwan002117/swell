//! One file that can also install itself: a copy in the user's programs, a line in the Start menu, and a place in
//! "Installed apps" from where Windows removes it. All of it belongs to the user, so no administrator is needed.

use crate::update::{self, Version};
use crate::{CLASS, apps, tray};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const LISTED: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Swell");
type Done = std::result::Result<(), String>;

/// Where the installed copy is.
pub fn home() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Programs\Swell\swell.exe"))
}

fn shortcut() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join(r"Microsoft\Windows\Start Menu\Programs\Swell.lnk"))
}

fn same(a: &Path, b: &Path) -> bool {
    a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
}

/// Whether this is the installed copy, and not a file in some folder.
pub fn installed() -> bool {
    matches!((std::env::current_exe(), home()), (Ok(me), Some(home)) if same(&me, &home))
}

/// Before the first window: true if the installed copy takes over and this one can end.
pub fn at_start(first: bool) -> bool {
    let Some(home) = home().filter(|_| !installed()) else { return false };
    let own = Version::own();
    let question = match home.exists().then(|| update::version_of(&home)) {
        // The installed one is as good as this one.
        Some(Some(there)) if there >= own => return Command::new(&home).spawn().is_ok(),
        Some(_) => format!("Swell is already installed. Update it to {own}?"),
        None if first => {
            "Install Swell on this computer?\n\nIt is copied to your programs and starts with Windows. You can delete the \
                          downloaded file afterwards.\n\nIf you choose No, Swell runs from this file, so keep it where it is."
                .to_string()
        }
        // Without this the old one would just open, and this newer one would end.
        None => match running().map(|pid| update::version_of(Path::new(&apps::path_of(pid)))) {
            Some(Some(there)) if there < own => format!(
                "Swell {there} is running. Install Swell {own} in its place?\n\nIt is copied to your programs. Your volumes \
                 and settings stay, and you can delete the downloaded files afterwards."
            ),
            _ => return false,
        },
    };
    if !ask(&question, MB_YESNO | MB_ICONQUESTION) {
        return false;
    }
    // Windows doesn't replace the file of a running program.
    if !quit_running() {
        sorry("Swell is still running. Quit it in the tray and try again.");
        return false;
    }
    match install().and_then(|_| Command::new(&home).arg("--installed").spawn().map_err(|e| e.to_string())) {
        Ok(_) => true,
        Err(why) => {
            sorry(&why);
            false
        }
    }
}

/// From the menu. True if this copy must now end, because the installed one waits for that.
pub fn from_menu() -> bool {
    let start = |home: PathBuf| Command::new(home).args(["--installed", &std::process::id().to_string()]).spawn();
    let done = install().and_then(|_| start(home().unwrap_or_default()).map_err(|e| e.to_string()));
    if let Err(why) = &done {
        sorry(why);
    }
    done.is_ok()
}

fn sorry(why: &str) {
    ask(&format!("Swell could not be installed.\n\n{why}"), MB_OK | MB_ICONWARNING);
}

/// Copies this program to the user's programs and tells Windows about it. Starts nothing.
pub fn install() -> Done {
    let text = |e: std::io::Error| e.to_string();
    let (home, me) = (home().ok_or("This account has no folder for programs.")?, std::env::current_exe().map_err(text)?);
    let folder = home.parent().ok_or("This account has no folder for programs.")?;
    if !same(&me, &home) {
        std::fs::create_dir_all(folder).map_err(text)?;
        // Read and written instead of copied, because a copy keeps the mark "from the internet" of a download.
        let new = home.with_extension("new.exe");
        std::fs::read(&me).and_then(|bytes| std::fs::write(&new, bytes)).map_err(text)?;
        std::fs::rename(&new, &home).map_err(text)?;
    }
    if let Some(link) = shortcut() {
        write_shortcut(&home, &link).map_err(|e| e.message())?;
    }
    let path = home.display().to_string();
    for (name, value) in [
        ("DisplayName", "Swell".to_string()),
        ("DisplayIcon", path.clone()),
        ("Publisher", "Bohuvuj".into()),
        ("InstallLocation", folder.display().to_string()),
        ("URLInfoAbout", env!("CARGO_PKG_HOMEPAGE").into()),
        ("UninstallString", format!("\"{path}\" --uninstall")),
        ("QuietUninstallString", format!("\"{path}\" --uninstall --quiet")),
    ] {
        write_text(name, &value);
    }
    write_number("NoModify", 1);
    write_number("NoRepair", 1);
    list_version(&home);
    tray::start_from(&home);
    Ok(())
}

/// After an update Windows should show the version that is there now.
pub fn refresh() {
    if installed()
        && let Some(home) = home()
    {
        list_version(&home);
    }
}

fn list_version(home: &Path) {
    write_text("DisplayVersion", env!("CARGO_PKG_VERSION"));
    write_number("EstimatedSize", home.metadata().map_or(0, |m| m.len() / 1024) as u32);
}

/// Removes everything Swell has written, and at last its own file.
pub fn uninstall(quiet: bool) {
    let Some(home) = home().filter(|_| installed()) else { return };
    let question =
        "Remove Swell from this computer?\n\nThe volumes it remembers are deleted too. Your apps keep the volume they have now.";
    if !quiet && !ask(question, MB_YESNO | MB_ICONQUESTION) {
        return;
    }
    if !quit_running() {
        if !quiet {
            ask("Swell is still running. Quit it in the tray and try again.", MB_OK | MB_ICONWARNING);
        }
        return;
    }
    if let Some(link) = shortcut() {
        let _ = std::fs::remove_file(link);
    }
    for part in ["new.exe", "old.exe"] {
        let _ = std::fs::remove_file(home.with_extension(part));
    }
    tray::forget_all();
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, LISTED);
    }
    if !quiet {
        ask("Swell has been removed.", MB_OK | MB_ICONINFORMATION);
    }
    // A running program can't delete its own file, so a command does it a moment later. The folder goes only if it is empty.
    // The paths are variables, so no sign in the name of the user can change the command.
    let _ = Command::new("cmd.exe")
        .raw_arg("/D /C ping -n 3 127.0.0.1 >nul & del /q \"%SWELL_FILE%\" & rmdir \"%SWELL_FOLDER%\"")
        .env("SWELL_FILE", &home)
        .env("SWELL_FOLDER", home.parent().unwrap_or(&home))
        .current_dir(std::env::temp_dir())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn();
}

/// The copy that shows its icon now.
fn running() -> Option<u32> {
    unsafe {
        let window = FindWindowW(CLASS, None).ok()?;
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        (pid != 0).then_some(pid)
    }
}

/// Asks the running copy to leave and waits for it.
fn quit_running() -> bool {
    unsafe {
        let Ok(window) = FindWindowW(CLASS, None) else { return true };
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        update::wait_for(pid)
    }
}

fn ask(text: &str, how: MESSAGEBOX_STYLE) -> bool {
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("Swell"), how | MB_SETFOREGROUND) == IDYES }
}

fn write_shortcut(to: &Path, link: &Path) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        shell.SetPath(&HSTRING::from(to))?;
        shell.SetDescription(w!("The volume of each app"))?;
        shell.cast::<IPersistFile>()?.Save(&HSTRING::from(link), true)
    }
}

fn write_text(name: &str, value: &str) {
    let (name, value) = (HSTRING::from(name), HSTRING::from(value));
    unsafe {
        let _ =
            RegSetKeyValueW(HKEY_CURRENT_USER, LISTED, &name, REG_SZ.0, Some(value.as_ptr() as _), (value.len() as u32 + 1) * 2);
    }
}

fn write_number(name: &str, value: u32) {
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, LISTED, &HSTRING::from(name), REG_DWORD.0, Some(&value as *const _ as _), 4);
    }
}
