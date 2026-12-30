//! What Swell remembers between starts: the volume you gave each app.
//! It is kept in the registry, one value per app, so nothing has to be read or written as a whole.

use crate::audio::Level;
use std::collections::HashMap;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::*;
use windows::core::*;

const APPS: PCWSTR = if cfg!(debug_assertions) { w!(r"Software\Swell Dev\Apps") } else { w!(r"Software\Swell\Apps") };

#[derive(Default)]
pub struct Memory {
    apps: HashMap<String, Level>,
}

impl Memory {
    pub fn load() -> Self {
        let mut apps = HashMap::new();
        unsafe {
            let mut key = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, APPS, None, KEY_READ, &mut key) != ERROR_SUCCESS {
                return Self::default();
            }
            for at in 0.. {
                // Names of values are at most 16383 characters. Longer texts than ours are not from Swell.
                let (mut name, mut length) = (vec![0u16; 16384], 16384);
                let (mut text, mut size) = ([0u16; 32], 64);
                let (to, name_at) = (Some(text.as_mut_ptr() as _), Some(PWSTR(name.as_mut_ptr())));
                let read = RegEnumValueW(key, at, name_at, &mut length, None, None, to, Some(&mut size));
                if read == windows::Win32::Foundation::ERROR_MORE_DATA {
                    continue;
                }
                if read != ERROR_SUCCESS {
                    break;
                }
                let text = String::from_utf16_lossy(&text[..size as usize / 2]);
                if let Some(level) = parse(&text) {
                    apps.insert(String::from_utf16_lossy(&name[..length as usize]), level);
                }
            }
            let _ = RegCloseKey(key);
        }
        Self { apps }
    }

    pub fn get(&self, app: &str) -> Option<Level> {
        self.apps.get(app).copied()
    }

    /// Writes only what is new.
    pub fn keep(&mut self, app: &str, level: Level) {
        if self.get(app).is_some_and(|l| same(l, level)) {
            return;
        }
        self.apps.insert(app.into(), level);
        let (name, text) = (HSTRING::from(app), HSTRING::from(write(level)));
        let size = (text.len() as u32 + 1) * 2;
        unsafe {
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, APPS, &name, REG_SZ.0, Some(text.as_ptr() as _), size);
        }
    }

    pub fn forget(&mut self) {
        self.apps.clear();
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, APPS);
        }
    }
}

/// Windows rounds volumes a little.
pub fn same(a: Level, b: Level) -> bool {
    a.muted == b.muted && (a.volume - b.volume).abs() < 0.004
}

fn write(level: Level) -> String {
    format!("{:.3}{}", level.volume, if level.muted { " muted" } else { "" })
}

fn parse(text: &str) -> Option<Level> {
    let mut words = text.trim_end_matches('\0').split(' ');
    let volume: f32 = words.next()?.parse().ok()?;
    let muted = match words.next() {
        None => false,
        Some("muted") => true,
        Some(_) => return None,
    };
    (0. ..=1.).contains(&volume).then_some(Level { volume, muted })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volume_comes_back_as_it_was() {
        for level in [Level { volume: 0.35, muted: false }, Level { volume: 0., muted: true }, Level { volume: 1., muted: true }]
        {
            assert!(same(parse(&write(level)).unwrap(), level));
        }
        assert!(same(parse("0.500\0").unwrap(), Level { volume: 0.5, muted: false }));
    }

    #[test]
    fn a_text_that_makes_no_sense_changes_no_volume() {
        for text in ["", "loud", "NaN", "inf", "-0.1", "1.5", "0.5 maybe"] {
            assert!(parse(text).is_none(), "{text}");
        }
    }
}
