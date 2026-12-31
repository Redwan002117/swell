//! What you can choose in Swell's settings, and where Swell keeps it.

use crate::tray::{self, MINE, number, set_number};
use std::collections::BTreeMap;
use windows::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::core::*;

const HIDDEN: PCWSTR = if cfg!(debug_assertions) { w!(r"Software\Swell Dev\Hidden") } else { w!(r"Software\Swell\Hidden") };

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Look {
    #[default]
    Windows,
    Light,
    Dark,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Accent {
    #[default]
    Swell,
    Windows,
    /// Red, green, blue.
    Own(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Size {
    Small,
    #[default]
    Normal,
    Large,
}

impl Size {
    pub fn scale(self) -> f32 {
        match self {
            Size::Small => 0.9,
            Size::Normal => 1.,
            Size::Large => 1.15,
        }
    }
}

/// What a shortcut does.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Which {
    Open,
    Mute,
    Louder,
    Quieter,
    /// The app in front, or the main volume when that one plays nothing.
    AppLouder,
    AppQuieter,
}

/// As they stand in the settings.
pub const SHORTCUTS: [Which; 6] = [Which::Open, Which::Louder, Which::Quieter, Which::AppLouder, Which::AppQuieter, Which::Mute];

impl Which {
    /// Where its keys are kept.
    fn place(self) -> PCWSTR {
        match self {
            Which::Open => w!("OpenKeys"),
            Which::Mute => w!("MuteKeys"),
            Which::Louder => w!("LouderKeys"),
            Which::Quieter => w!("QuieterKeys"),
            Which::AppLouder => w!("AppLouderKeys"),
            Which::AppQuieter => w!("AppQuieterKeys"),
        }
    }
}

/// Keys that are pressed together: Alt, Ctrl, Shift and Windows as bits 16 to 19, and the key itself below. 0 is none.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Keys {
    pub code: u32,
    pub name: String,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// Not a choice: whether this copy is the installed one.
    pub installed: bool,
    pub start: bool,
    pub remember: bool,
    pub updates: bool,
    pub look: Look,
    pub accent: Accent,
    pub size: Size,
    pub keys: [Keys; SHORTCUTS.len()],
    /// Apps that are not in the list, with the name they had.
    pub hidden: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            installed: true,
            start: true,
            remember: true,
            updates: true,
            look: Look::default(),
            accent: Accent::default(),
            size: Size::default(),
            keys: Default::default(),
            hidden: BTreeMap::new(),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Change {
    Start(bool),
    Remember(bool),
    Updates(bool),
    Look(Look),
    Accent(Accent),
    Size(Size),
    Keys(Which, Keys),
    Hide(String, String),
    Unhide(String),
}

impl Settings {
    pub fn change(&mut self, to: &Change) {
        match to.clone() {
            Change::Start(on) => self.start = on,
            Change::Remember(on) => self.remember = on,
            Change::Updates(on) => self.updates = on,
            Change::Look(look) => self.look = look,
            Change::Accent(accent) => self.accent = accent,
            Change::Size(size) => self.size = size,
            Change::Keys(which, keys) => self.keys[which as usize] = keys,
            Change::Hide(key, name) => {
                self.hidden.insert(key, name);
            }
            Change::Unhide(key) => {
                self.hidden.remove(&key);
            }
        }
    }

    pub fn load() -> Self {
        let keys = |which: Which| {
            let code = number(MINE, which.place()).filter(|c| usable(*c)).unwrap_or(0);
            Keys { code, name: name_of(code) }
        };
        Self {
            installed: crate::install::installed(),
            start: tray::starts_with_windows(),
            remember: tray::remembers(),
            updates: tray::looks_for_updates(),
            look: match number(MINE, w!("Theme")) {
                Some(1) => Look::Light,
                Some(2) => Look::Dark,
                _ => Look::Windows,
            },
            // Before 0.2.2 there was only the choice between Swell's colour and the one of Windows.
            accent: accent_from(number(MINE, w!("Accent")).or(number(MINE, w!("WindowsAccent"))).unwrap_or(0)),
            size: match number(MINE, w!("Size")) {
                Some(1) => Size::Small,
                Some(2) => Size::Large,
                _ => Size::Normal,
            },
            keys: {
                let mut all: [Keys; SHORTCUTS.len()] = Default::default();
                SHORTCUTS.into_iter().for_each(|which| all[which as usize] = keys(which));
                all
            },
            hidden: hidden(),
        }
    }
}

const OWN: u32 = 1 << 24;

fn accent_from(number: u32) -> Accent {
    match number {
        0 => Accent::Swell,
        n if n & OWN != 0 => Accent::Own(n & 0xFFFFFF),
        _ => Accent::Windows,
    }
}

fn accent_to(accent: Accent) -> u32 {
    match accent {
        Accent::Swell => 0,
        Accent::Windows => 1,
        Accent::Own(rgb) => OWN | rgb,
    }
}

/// Keeps one change for the next start.
pub fn keep(change: &Change) {
    match change {
        Change::Start(on) => tray::start_with_windows(*on),
        Change::Remember(on) => set_number(w!("Remember"), *on as u32),
        Change::Updates(on) => set_number(w!("Updates"), *on as u32),
        Change::Look(look) => set_number(w!("Theme"), *look as u32),
        Change::Accent(accent) => set_number(w!("Accent"), accent_to(*accent)),
        Change::Size(size) => set_number(
            w!("Size"),
            match size {
                Size::Normal => 0,
                Size::Small => 1,
                Size::Large => 2,
            },
        ),
        Change::Keys(which, keys) => set_number(which.place(), keys.code),
        Change::Hide(key, name) => {
            let (key, name) = (HSTRING::from(key), HSTRING::from(name));
            let size = (name.len() as u32 + 1) * 2;
            unsafe {
                let _ = RegSetKeyValueW(HKEY_CURRENT_USER, HIDDEN, &key, REG_SZ.0, Some(name.as_ptr() as _), size);
            }
        }
        Change::Unhide(key) => unsafe {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, HIDDEN, &HSTRING::from(key));
        },
    }
}

fn hidden() -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, HIDDEN, None, KEY_READ, &mut key) != ERROR_SUCCESS {
            return all;
        }
        for at in 0.. {
            let (mut app, mut length) = (vec![0u16; 16384], 16384);
            let (mut name, mut size) = (vec![0u16; 1024], 2048);
            let (to, app_at) = (Some(name.as_mut_ptr() as _), Some(PWSTR(app.as_mut_ptr())));
            let read = RegEnumValueW(key, at, app_at, &mut length, None, None, to, Some(&mut size));
            if read == ERROR_MORE_DATA {
                continue;
            }
            if read != ERROR_SUCCESS {
                break;
            }
            let name = String::from_utf16_lossy(&name[..size as usize / 2]).trim_end_matches('\0').to_string();
            all.insert(String::from_utf16_lossy(&app[..length as usize]), name);
        }
        let _ = RegCloseKey(key);
    }
    all
}

/// The keys that are down together with this one.
pub fn with_held(key: u16) -> u32 {
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) < 0 };
    let held = [
        (down(VK_MENU), MOD_ALT),
        (down(VK_CONTROL), MOD_CONTROL),
        (down(VK_SHIFT), MOD_SHIFT),
        (down(VK_LWIN) || down(VK_RWIN), MOD_WIN),
    ];
    held.into_iter().filter(|(on, _)| *on).fold(key as u32, |all, (_, bit)| all | bit.0 << 16)
}

/// Ctrl, Alt and the like do nothing alone.
pub fn only_held(key: u16) -> bool {
    matches!(
        VIRTUAL_KEY(key),
        VK_MENU
            | VK_CONTROL
            | VK_SHIFT
            | VK_LWIN
            | VK_RWIN
            | VK_LMENU
            | VK_RMENU
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_CAPITAL
            | VK_NUMLOCK
    )
}

/// A letter alone, or with Shift, would be taken away from every other program.
pub fn usable(code: u32) -> bool {
    let (key, held) = (code as u16, HOT_KEY_MODIFIERS(code >> 16));
    let extra = (VK_F13.0..=VK_F24.0).contains(&key);
    key != 0 && code >> 20 == 0 && !only_held(key) && (extra || held.0 & (MOD_ALT.0 | MOD_CONTROL.0 | MOD_WIN.0) != 0)
}

pub fn name_of(code: u32) -> String {
    if code == 0 {
        return String::new();
    }
    let held = HOT_KEY_MODIFIERS(code >> 16);
    let mut name = String::new();
    for (bit, text) in [(MOD_WIN, "Win+"), (MOD_CONTROL, "Ctrl+"), (MOD_ALT, "Alt+"), (MOD_SHIFT, "Shift+")] {
        if held.contains(bit) {
            name += text;
        }
    }
    name + &key_name(code as u16)
}

fn key_name(key: u16) -> String {
    if (VK_F1.0..=VK_F24.0).contains(&key) {
        return format!("F{}", key - VK_F1.0 + 1);
    }
    unsafe {
        let scan = MapVirtualKeyW(key as u32, MAPVK_VK_TO_VSC_EX);
        // Bit 24 tells the arrows from the numbers beside them.
        let far = (scan >> 8 != 0) as u32;
        let mut text = [0u16; 32];
        let long = GetKeyNameTextW(((scan & 0xFF) << 16 | far << 24) as i32, &mut text);
        if long > 0 { String::from_utf16_lossy(&text[..long as usize]) } else { format!("key {key}") }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_needs_ctrl_alt_or_windows() {
        let with = |held: HOT_KEY_MODIFIERS, key: VIRTUAL_KEY| held.0 << 16 | key.0 as u32;
        assert!(usable(with(MOD_CONTROL | MOD_ALT, VK_S)));
        assert!(usable(with(HOT_KEY_MODIFIERS(0), VK_F13)));
        for wrong in [with(HOT_KEY_MODIFIERS(0), VK_S), with(MOD_SHIFT, VK_S), with(MOD_CONTROL, VK_SHIFT), 0, u32::MAX] {
            assert!(!usable(wrong), "{wrong:x}");
        }
        assert_eq!(name_of(with(MOD_ALT | MOD_CONTROL, VK_F9)), "Ctrl+Alt+F9");
    }

    #[test]
    fn every_shortcut_has_a_place_of_its_own() {
        let mut places: Vec<_> = SHORTCUTS.iter().map(|w| unsafe { w.place().to_string().unwrap() }).collect();
        let mut slots: Vec<_> = SHORTCUTS.iter().map(|w| *w as usize).collect();
        places.sort();
        places.dedup();
        slots.sort();
        assert_eq!((places.len(), slots), (6, vec![0, 1, 2, 3, 4, 5]));
    }

    #[test]
    fn colours_come_back_as_they_were() {
        for accent in [Accent::Swell, Accent::Windows, Accent::Own(0), Accent::Own(0xF5B84B)] {
            assert_eq!(accent_from(accent_to(accent)), accent);
        }
    }
}
