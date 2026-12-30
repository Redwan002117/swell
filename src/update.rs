//! New versions. Swell looks for one now and then, says so, and installs it only after a click.
//! What arrives must be signed with our key. The old program stays until the new one has shown that it runs.

use crate::tray;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

/// Where releases are, and the public half of the key that signs them. `build.rs` sets both, so that a test can use others.
const FROM: &str = env!("SWELL_FROM");
const KEY: &[u8] = include_bytes!(env!("SWELL_KEY"));
/// Swell has no reason to ever be bigger than this.
const LARGEST: usize = 32 << 20;
/// Versions before 0.2.4 read no more than 4096 bytes of `swell.update`, so `tools/release.ps1` stays below that.
const LARGEST_NOTE: usize = 16 << 10;
const FIRST: Duration = Duration::from_secs(40);
const EVERY: Duration = Duration::from_secs(6 * 3600);
/// After no answer.
const SOON: Duration = Duration::from_secs(600);
/// How long the old program waits for the new one.
const PATIENCE: Duration = Duration::from_secs(20);
/// How long the old copy has to end by itself.
const GRACE: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    pub fn own() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }

    /// Three numbers and nothing else, so a test version is never offered.
    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|p| p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok())?);
        let version = Self(parts.next()??, parts.next()??, parts.next()??);
        (parts.next().is_none() && version.0.max(version.1).max(version.2) < 1024).then_some(version)
    }

    /// As one number, for the registry.
    fn pack(self) -> u32 {
        self.0 << 20 | self.1 << 10 | self.2
    }

    fn unpack(n: u32) -> Self {
        Self(n >> 20, n >> 10 & 1023, n & 1023)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// What `swell.update` says about the newest release.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub version: Version,
    size: usize,
    sum: String,
    /// What is new in it, as in `CHANGELOG.md`. Signed like the rest.
    pub notes: String,
}

pub enum News {
    Here(Version),
    Newest,
    Silence,
    /// The new program is in place and waits for this one to end.
    Installed,
    Failed(String),
}

/// How far an update is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Fetching {
        got: usize,
        size: usize,
    },
    /// The new program is written and asked for its version. A virus scanner looks at it first, and that can take a while.
    Checking(Instant),
}

#[derive(Default)]
struct State {
    offer: Option<Offer>,
    busy: bool,
    step: Option<Step>,
    news: Vec<News>,
}
static STATE: Mutex<State> = Mutex::new(State { offer: None, busy: false, step: None, news: vec![] });

/// What is new in the version that is offered.
pub fn notes() -> String {
    STATE.lock().unwrap().offer.as_ref().map(|o| o.notes.clone()).unwrap_or_default()
}

/// The newer version, if there is one.
pub fn offered() -> Option<Version> {
    STATE.lock().unwrap().offer.as_ref().map(|o| o.version)
}

pub fn busy() -> bool {
    STATE.lock().unwrap().busy
}

/// Nothing while no update runs.
pub fn step() -> Option<Step> {
    STATE.lock().unwrap().step
}

pub fn news() -> Vec<News> {
    std::mem::take(&mut STATE.lock().unwrap().news)
}

/// Every change, with pictures.
pub const PAGE: PCWSTR = w!("https://swell.bohuvuj.com/changelog");

/// Runs in the background and calls `tell` when there is news.
pub fn watch(tell: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        std::thread::sleep(FIRST);
        // By now the old program has seen that this one is well.
        if let Ok(exe) = std::env::current_exe()
            && !busy()
        {
            for file in [next_to(&exe, "new"), next_to(&exe, "old")] {
                let _ = std::fs::remove_file(file);
            }
        }
        loop {
            // Right after signing in or waking up there may be no network yet.
            let answered = !tray::looks_for_updates() || busy() || look(false, &tell);
            std::thread::sleep(if answered { EVERY } else { SOON });
        }
    });
}

/// Someone asked, so they also hear that there is nothing new.
pub fn look_now(tell: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        look(true, &tell);
    });
}

/// Whether there was an answer.
fn look(asked: bool, tell: &dyn Fn()) -> bool {
    let answer = fetch(&format!("{FROM}/latest/download/swell.update"), LARGEST_NOTE, |_| {});
    let offer = match &answer {
        Ok(bytes) => read(bytes, KEY).filter(|o| o.version > Version::own()),
        Err(_) => None,
    };
    let answered = answer.is_ok();
    let mut state = STATE.lock().unwrap();
    if state.busy {
        return answered;
    }
    let news = match (&offer, answer) {
        // Each version is news only once.
        (Some(o), _) if asked || tray::version("Told") != Some(o.version.pack()) => {
            tray::set_version("Told", o.version.pack());
            Some(News::Here(o.version))
        }
        (None, Ok(_)) if asked => Some(News::Newest),
        (None, Err(_)) if asked => Some(News::Silence),
        _ => None,
    };
    // Without an answer, what was found before still counts.
    if offer.is_some() {
        state.offer = offer;
    }
    state.news.extend(news);
    drop(state);
    tell();
    answered
}

/// Fetches the offered version and puts it in place. After `News::Installed` this program only has to end.
pub fn install(tell: impl Fn() + Send + 'static) {
    let offer = {
        let mut state = STATE.lock().unwrap();
        let Some(offer) = state.offer.clone().filter(|_| !state.busy) else { return };
        state.busy = true;
        state.step = Some(Step::Fetching { got: 0, size: offer.size });
        offer
    };
    std::thread::spawn(move || {
        let now = |step| {
            STATE.lock().unwrap().step = Some(step);
            tell();
        };
        let done = std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| {
            let bytes = fetch(&format!("{FROM}/download/v{}/swell.exe", offer.version), offer.size, |got| {
                now(Step::Fetching { got, size: offer.size })
            })?;
            if bytes.len() < offer.size {
                return Err("The download broke off.".into());
            }
            if bytes.len() != offer.size || hex(&sha256(&bytes)) != offer.sum {
                return Err("This is not the published file.".into());
            }
            now(Step::Checking(Instant::now()));
            replace(&exe, &bytes, offer.version)
        });
        let mut state = STATE.lock().unwrap();
        state.busy = done.is_ok();
        state.step = state.step.filter(|_| done.is_ok());
        state.news.push(done.map_or_else(News::Failed, |_| News::Installed));
        drop(state);
        tell();
    });
}

/// Something to say about the version that runs now, once after each update.
pub fn begin() -> Option<(String, &'static str, bool)> {
    let own = Version::own();
    let ran = tray::version("Ran");
    tray::set_version("Ran", own.pack());
    if let Some(failed) = tray::version("Failed").filter(|f| *f != 0) {
        tray::set_version("Failed", 0);
        return Some((format!("Swell {} did not start", Version::unpack(failed)), "So the version before it is back.", false));
    }
    ran.is_some_and(|r| Version::unpack(r) < own)
        .then(|| (format!("Swell is now {own}"), "Click here to see what changed.", true))
}

/// `swell 1.2.3`, `size …`, `sha256 …`, then what is new since 0.2.4, and in the last line the signature of the lines before it.
fn read(file: &[u8], key: &[u8]) -> Option<Offer> {
    let text = std::str::from_utf8(file).ok()?;
    let at = text.rfind("sign ")?;
    let (said, sign) = (&text[..at], unhex(text[at + 5..].trim_end())?);
    if !signed(said.as_bytes(), &sign, key) {
        return None;
    }
    let mut lines = said.lines();
    let version = Version::parse(lines.next()?.strip_prefix("swell ")?)?;
    let size = lines.next()?.strip_prefix("size ")?.parse().ok().filter(|s| (1..=LARGEST).contains(s))?;
    let sum = lines.next()?.strip_prefix("sha256 ")?.to_string();
    let notes = lines.collect::<Vec<_>>().join("\n");
    Some(Offer { version, size, sum, notes })
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    let mut sum = [0; 32];
    let done = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut sum) };
    assert!(done.is_ok(), "Windows can always make a SHA-256");
    sum
}

fn signed(what: &[u8], sign: &[u8], key: &[u8]) -> bool {
    unsafe {
        let mut public = BCRYPT_KEY_HANDLE::default();
        if BCryptImportKeyPair(BCRYPT_RSA_ALG_HANDLE, None, BCRYPT_RSAPUBLIC_BLOB, &mut public, key, 0).is_err() {
            return false;
        }
        let padding = BCRYPT_PKCS1_PADDING_INFO { pszAlgId: BCRYPT_SHA256_ALGORITHM };
        let good = BCryptVerifySignature(public, Some(&padding as *const _ as _), &sha256(what), sign, BCRYPT_PAD_PKCS1);
        let _ = BCryptDestroyKey(public);
        good == STATUS_SUCCESS
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let good = text.len().is_multiple_of(2) && text.bytes().all(|b| b.is_ascii_hexdigit());
    good.then(|| (0..text.len()).step_by(2).filter_map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect())
}

struct Handle(*mut core::ffi::c_void);

impl Handle {
    fn new(raw: *mut core::ffi::c_void) -> Result<Self> {
        if raw.is_null() { Err(Error::from_thread()) } else { Ok(Self(raw)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

/// Downloads with the proxy that Windows uses. Windows never follows a link from https to http here.
fn fetch(url: &str, largest: usize, arrived: impl Fn(usize)) -> std::result::Result<Vec<u8>, String> {
    let (safe, rest) = match url.strip_prefix("https://") {
        Some(rest) => (true, rest),
        None => (false, url.strip_prefix("http://").ok_or("not an address")?),
    };
    let (host, path) = rest.split_once('/').ok_or("not an address")?;
    let (host, port) = match host.split_once(':') {
        Some((host, port)) => (host, port.parse().map_err(|_| "not a port")?),
        None => (host, if safe { 443 } else { 80 }),
    };
    let get = || -> Result<(u32, Vec<u8>)> {
        unsafe {
            let agent = HSTRING::from(format!("Swell/{}", Version::own()));
            let session = Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
            WinHttpSetTimeouts(session.0, 15_000, 15_000, 15_000, 30_000)?;
            let server = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), port, 0))?;
            let flags = if safe { WINHTTP_FLAG_SECURE } else { Default::default() };
            let path = HSTRING::from(format!("/{path}"));
            let request = WinHttpOpenRequest(server.0, w!("GET"), &path, None, None, std::ptr::null(), flags);
            let request = Handle::new(request)?;
            WinHttpSendRequest(request.0, None, None, 0, 0, 0)?;
            WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;
            let (mut status, mut size) = (0u32, 4u32);
            let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
            WinHttpQueryHeaders(request.0, what, None, Some(&mut status as *mut _ as _), &mut size, std::ptr::null_mut())?;
            let (mut all, mut part) = (vec![], vec![0u8; 64 << 10]);
            while all.len() <= largest {
                let mut n = 0;
                WinHttpReadData(request.0, part.as_mut_ptr() as _, part.len() as u32, &mut n)?;
                if n == 0 {
                    break;
                }
                all.extend_from_slice(&part[..n as usize]);
                arrived(all.len());
            }
            Ok((status, all))
        }
    };
    match get() {
        Ok((200, all)) if all.len() <= largest => Ok(all),
        Ok((200, _)) => Err("The download is too big.".into()),
        Ok((status, _)) => Err(format!("GitHub answered with {status}.")),
        Err(_) => Err("GitHub can't be reached.".into()),
    }
}

/// `swell.exe` and `new` make `swell.new.exe`.
fn next_to(exe: &Path, what: &str) -> PathBuf {
    exe.with_extension(format!("{what}.exe"))
}

fn replace(exe: &Path, bytes: &[u8], version: Version) -> std::result::Result<(), String> {
    let (new, old) = (next_to(exe, "new"), next_to(exe, "old"));
    let locked = |_| "Swell can't change its own file here.".to_string();
    let write = || {
        let mut file = std::fs::File::create(&new)?;
        file.write_all(bytes)?;
        file.sync_all()
    };
    write().map_err(locked)?;
    if says(&new).as_deref() != Some(&format!("Swell {version}")) {
        let _ = std::fs::remove_file(&new);
        return Err("The new version doesn't start here.".into());
    }
    let _ = std::fs::remove_file(&old);
    // Windows lets a running program be renamed, but not overwritten.
    let back = |e| {
        let _ = std::fs::rename(&old, exe);
        e
    };
    let swapped = std::fs::rename(exe, &old).and_then(|_| std::fs::rename(&new, exe).map_err(back)).and_then(|_| {
        let pid = std::process::id().to_string();
        Command::new(&old).args(["--take-over", &pid]).arg(version.pack().to_string()).spawn().map_err(|e| {
            let _ = std::fs::remove_file(exe);
            back(e)
        })
    });
    swapped.map(drop).map_err(|e| {
        let _ = std::fs::remove_file(&new);
        locked(e)
    })
}

/// What a program answers to `--version`.
fn says(exe: &Path) -> Option<String> {
    let mut asked =
        Command::new(exe).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    // A virus scanner looks at a new program first, and that can take a while.
    let end = ended(&mut asked, PATIENCE);
    if end.is_none() {
        let _ = asked.kill();
    }
    let mut text = String::new();
    asked.stdout.take()?.take(100).read_to_string(&mut text).ok()?;
    (end == Some(true)).then(|| text.trim().to_string())
}

/// Whether it ended well, or nothing if it still runs after that time.
fn ended(program: &mut Child, time: Duration) -> Option<bool> {
    let since = Instant::now();
    loop {
        if let Ok(Some(status)) = program.try_wait() {
            return Some(status.success());
        }
        if since.elapsed() > time {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Waits until that program has ended. False if it takes too long.
pub fn wait_for(pid: u32) -> bool {
    unsafe {
        let Ok(program) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return true };
        let gone = WaitForSingleObject(program, PATIENCE.as_millis() as u32) == WAIT_OBJECT_0;
        let _ = CloseHandle(program);
        gone
    }
}

/// The same, but a program that doesn't go by itself is ended. An open menu can swallow what tells it to end, and the
/// update would then be taken back for no reason.
fn see_off(pid: u32) -> bool {
    unsafe {
        let Ok(program) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) else { return wait_for(pid) };
        let mut gone = WaitForSingleObject(program, GRACE.as_millis() as u32) == WAIT_OBJECT_0;
        if !gone {
            let _ = TerminateProcess(program, 1);
            gone = WaitForSingleObject(program, PATIENCE.as_millis() as u32) == WAIT_OBJECT_0;
        }
        let _ = CloseHandle(program);
        gone
    }
}

/// The version of another copy of Swell.
pub fn version_of(exe: &Path) -> Option<Version> {
    Version::parse(says(exe)?.strip_prefix("Swell ")?)
}

/// The old program under its new name: waits for the running copy to end and starts the new one.
/// If that one does not get to its window, the old one takes its place again.
pub fn take_over(class: PCWSTR, pid: u32, version: u32) {
    let Ok(me) = std::env::current_exe() else { return };
    let Some(exe) = me.to_str().and_then(|p| p.strip_suffix(".old.exe")).map(|p| PathBuf::from(format!("{p}.exe"))) else {
        return;
    };
    let gone = see_off(pid);
    let well = gone
        && Command::new(&exe).spawn().is_ok_and(|mut program| {
            let since = Instant::now();
            loop {
                match ended(&mut program, Duration::from_millis(200)) {
                    // Someone may have quit it already.
                    Some(good) => return good,
                    None if has_window(class, program.id()) => break,
                    None if since.elapsed() > PATIENCE => {
                        let _ = program.kill();
                        let _ = program.wait();
                        return false;
                    }
                    None => {}
                }
            }
            // It must also survive its first seconds.
            ended(&mut program, Duration::from_secs(4)).unwrap_or(true)
        });
    if well {
        return;
    }
    let new = next_to(&exe, "new");
    let _ = std::fs::remove_file(&new);
    if std::fs::rename(&exe, &new).and_then(|_| std::fs::rename(&me, &exe)).is_ok() {
        tray::set_version("Failed", version);
    }
    if gone {
        let _ = Command::new(&exe).spawn();
    }
}

fn has_window(class: PCWSTR, pid: u32) -> bool {
    unsafe {
        let mut owner = 0;
        FindWindowW(class, None).is_ok_and(|w| GetWindowThreadProcessId(w, Some(&mut owner)) != 0) && owner == pid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made once with a key that was thrown away.
    const TEST_KEY: &[u8] = include_bytes!("../assets/test.key");
    const GOOD: &str = include_str!("../assets/test.update");

    #[test]
    fn versions_are_compared_as_numbers() {
        let v = |t| Version::parse(t);
        assert!(v("0.10.0") > v("0.9.9") && v("1.0.0") > v("0.99.99"));
        for odd in ["", "1", "1.2", "1.2.3.4", "1.2.3-beta", "v1.2.3", "1..2", "+1.2.3", "1.2.1024"] {
            assert_eq!(v(odd), None, "{odd}");
        }
        assert_eq!(Version::unpack(v("1.22.333").unwrap().pack()), Version(1, 22, 333));
    }

    #[test]
    fn a_signed_file_is_an_offer() {
        let offer = read(GOOD.as_bytes(), TEST_KEY).unwrap();
        assert_eq!((offer.version, offer.size, offer.sum), (Version(9, 8, 7), 3, hex(&sha256(b"abc"))));
        let notes = crate::notes::read(&offer.notes);
        assert_eq!((notes.len(), notes[0].version.as_str(), notes[0].lines.len()), (1, "9.8.7", 2));
        // The same file is worth nothing to the real program.
        assert_eq!(read(GOOD.as_bytes(), KEY), None);
    }

    #[test]
    fn a_changed_file_is_none() {
        let longer = format!("swell 9.9.9\n{GOOD}");
        let unsigned = GOOD.split("sign ").next().unwrap();
        for bad in [
            &GOOD.replace("9.8.7", "9.8.8"),
            &GOOD.replace("size 3", "size 4"),
            &GOOD.replace("Bold", "Bald"),
            &longer,
            unsigned,
            "",
            "sign ",
            "sign é",
        ] {
            assert_eq!(read(bad.as_bytes(), TEST_KEY), None, "{bad}");
        }
    }

    #[test]
    fn a_wrong_file_leaves_the_program_alone() {
        let folder = std::env::temp_dir().join(format!("swell-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("swell 0.1.0.exe");
        std::fs::write(&exe, "the old one").unwrap();
        assert!(replace(&exe, b"not a program", Version(9, 9, 9)).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "the old one");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
