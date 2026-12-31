//! Everything that talks to Windows about sound, on one thread of its own.
//! The window sends `Cmd`s here and reads the latest `Snap` and `Peaks`; it never waits for sound calls.

use crate::apps::{self, Icon};
use crate::memory::{Memory, same};
use crate::pace;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_DeviceDesc, PKEY_Device_EnumeratorName, PKEY_Device_FriendlyName};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::WinRT::RoGetActivationFactory;
use windows::core::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Speakers,
    Headphones,
    Screen,
    /// The call side of a Bluetooth headset: it can use the microphone, but music sounds poor.
    Calls,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub kind: Kind,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Level {
    pub volume: f32,
    pub muted: bool,
}

impl Level {
    /// One press of a shortcut: to the next even number, as the keys of Windows do. Louder ends muting, but quieter must never be
    /// what makes a muted computer play.
    pub fn step(self, louder: bool) -> Level {
        // A little room, because 0.46 is not exactly 23 steps.
        let steps = self.volume * 50.;
        let volume = if louder { (steps + 0.02).floor() + 1. } else { (steps - 0.02).ceil() - 1. } / 50.;
        Level { volume: volume.clamp(0., 1.), muted: self.muted && !louder }
    }
}

#[derive(Clone)]
pub struct App {
    pub key: String,
    pub name: String,
    pub icon: Option<Arc<Icon>>,
    pub level: Level,
    /// Makes sound right now.
    pub playing: bool,
    /// The output it plays on.
    pub device: String,
    /// The output it was told to use, or none when it follows the default.
    pub route: Option<String>,
    pub system: bool,
}

#[derive(Clone, Default)]
pub struct Snap {
    pub outputs: Vec<Device>,
    pub output: Option<Device>,
    pub master: Level,
    pub mic: Option<(Device, Level)>,
    pub apps: Vec<App>,
    /// How often `Cmd::Step` was done, and which app the last one changed. None is the main volume.
    pub steps: u32,
    pub stepped: Option<String>,
}

#[derive(Clone, Default)]
pub struct Peaks {
    pub master: f32,
    pub apps: HashMap<String, f32>,
}

pub enum Cmd {
    Show,
    Hide,
    /// Outputs or the default changed.
    Devices,
    /// Something else changed the main volume.
    Changed,
    Master(f32),
    MuteMaster(bool),
    MuteMic(bool),
    /// Louder or quieter for this program, or for everything when it plays nothing.
    Step(u32, bool),
    App(String, f32),
    MuteApp(String, bool),
    Default(String),
    Route(String, Option<String>),
    /// A program began to use sound.
    Started,
    /// Whether to keep the volume of each app for its next start.
    Remember(bool),
}

#[derive(Clone, Default)]
pub struct Shared {
    pub snap: Arc<Mutex<Snap>>,
    pub peaks: Arc<Mutex<Peaks>>,
}

/// Starts the sound thread. `changed` is called, on that thread, after each new `Snap`.
pub fn start(remember: bool, changed: impl Fn() + Send + 'static) -> (Sender<Cmd>, Shared) {
    let (tx, rx) = channel();
    let shared = Shared::default();
    let (back, out) = (tx.clone(), shared.clone());
    std::thread::Builder::new()
        .name("sound".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            let changed: Arc<dyn Fn()> = Arc::new(changed);
            // Right after signing in, the sound of Windows may not be ready yet.
            for tries in 0.. {
                match Worker::new(back.clone(), out.clone(), remember, changed.clone()) {
                    Ok(mut worker) => return worker.run(rx),
                    Err(error) => eprintln!("sound: {error}"),
                }
                std::thread::sleep(Duration::from_secs(if tries < 30 { 2 } else { 30 }));
            }
        })
        .expect("a thread");
    (tx, shared)
}

/// For finding problems: every sound stream as Windows reports it, one per line.
pub fn report() -> String {
    let mut out = String::new();
    let written = (|| -> Result<()> {
        unsafe {
            let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            for (device, mm) in list(&enumerator)? {
                sessions_on(&mm, |control| {
                    let pid = control.GetProcessId().unwrap_or(0);
                    let peak = control.cast::<IAudioMeterInformation>()?.GetPeakValue()?;
                    let volume = control.cast::<ISimpleAudioVolume>()?.GetMasterVolume()?;
                    let (name, _) = apps::who(pid).look();
                    let route = router().map(|_| get_route(pid).unwrap_or("default".into()));
                    let route = route.unwrap_or_else(|e| format!("unknown, {e}"));
                    let state = control.GetState()?.0;
                    out += &format!(
                        "{} | {name} ({pid}) | state {state} | volume {volume:.3} | level {peak:.4} | goes to {route}\n",
                        device.name
                    );
                    Ok(())
                })?;
            }
        }
        Ok(())
    })();
    if let Err(error) = written {
        out += &format!("{error}\n");
    }
    out
}

struct Session {
    key: String,
    pid: u32,
    device: String,
    volume: ISimpleAudioVolume,
    meter: Option<IAudioMeterInformation>,
    control: IAudioSessionControl2,
    playing: bool,
}

struct Worker {
    enumerator: IMMDeviceEnumerator,
    _watch: IMMNotificationClient,
    tx: Sender<Cmd>,
    shared: Shared,
    changed: Arc<dyn Fn()>,
    /// Asks for word of each program that begins to use sound, on the outputs there are now.
    listen: Sender<()>,
    memory: Option<Memory>,
    /// The streams that already got their volume back.
    known: HashSet<String>,
    outputs: Vec<(Device, IMMDevice)>,
    main: Option<Main>,
    mic: Option<(Device, IAudioEndpointVolume)>,
    sessions: Vec<Session>,
    who: HashMap<u32, apps::Who>,
    looks: HashMap<String, (String, Option<Arc<Icon>>)>,
    routes: HashMap<u32, Option<String>>,
    visible: bool,
    steps: u32,
    stepped: Option<String>,
    /// The program that was in front for the last step, and when.
    front: Option<(String, Instant)>,
}

struct Main {
    device: Device,
    volume: IAudioEndpointVolume,
    meter: IAudioMeterInformation,
    watch: IAudioEndpointVolumeCallback,
}

impl Drop for Main {
    fn drop(&mut self) {
        unsafe {
            let _ = self.volume.UnregisterControlChangeNotify(&self.watch);
        }
    }
}

impl Worker {
    fn new(tx: Sender<Cmd>, shared: Shared, remember: bool, changed: Arc<dyn Fn()>) -> Result<Self> {
        unsafe {
            let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let watch: IMMNotificationClient = DeviceWatch(Mutex::new(tx.clone())).into();
            enumerator.RegisterEndpointNotificationCallback(&watch)?;
            Ok(Self {
                enumerator,
                _watch: watch,
                listen: listen(tx.clone()),
                memory: remember.then(Memory::load),
                known: HashSet::new(),
                tx,
                shared,
                changed,
                outputs: vec![],
                main: None,
                mic: None,
                sessions: vec![],
                who: HashMap::new(),
                looks: HashMap::new(),
                routes: HashMap::new(),
                visible: false,
                steps: 0,
                stepped: None,
                front: None,
            })
        }
    }

    fn run(&mut self, rx: Receiver<Cmd>) {
        self.devices();
        self.find_sessions();
        self.publish();
        let mut found = Instant::now();
        let mut read = Instant::now();
        loop {
            // Hidden: sleep until something happens. Open: read the levels about once per picture.
            let first = if self.visible {
                match rx.recv_timeout(if pace::calm() { pace::EASY } else { Duration::from_millis(15) }) {
                    Ok(cmd) => Some(cmd),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                match rx.recv() {
                    Ok(cmd) => Some(cmd),
                    Err(_) => return,
                }
            };
            let mut stale = false;
            let mut devices = false;
            let mut sessions = false;
            let mut started = false;
            for cmd in first.into_iter().chain(rx.try_iter()) {
                match cmd {
                    Cmd::Show => {
                        self.visible = true;
                        // The sound of Windows can start again without a word, and then nothing from before answers.
                        devices |= self.main.as_ref().is_none_or(|m| unsafe { m.volume.GetMute() }.is_err());
                        self.routes.clear();
                        sessions = true;
                    }
                    Cmd::Hide => {
                        self.visible = false;
                        self.sessions.clear();
                        *self.shared.peaks.lock().unwrap() = Peaks::default();
                    }
                    Cmd::Devices => devices = true,
                    Cmd::Started => started = true,
                    Cmd::Remember(on) => {
                        match &mut self.memory {
                            Some(memory) if !on => memory.forget(),
                            _ => {}
                        }
                        self.memory = on.then(Memory::load);
                    }
                    Cmd::Changed => stale = true,
                    Cmd::Step(pid, louder) => {
                        self.step(pid, louder);
                        stale = true;
                    }
                    other => sessions |= self.act(other),
                }
            }
            if devices {
                self.devices();
                self.routes.clear();
                sessions = true;
            }
            if self.visible && (sessions || started || found.elapsed() > Duration::from_millis(600)) {
                self.find_sessions();
                found = Instant::now();
                stale = true;
            } else if started && self.memory.is_some() {
                // Give it its volume, then rest again.
                self.find_sessions();
                self.sessions.clear();
            }
            if self.visible {
                self.peaks();
                stale |= read.elapsed() > Duration::from_millis(150);
            }
            if stale || devices {
                self.publish();
                read = Instant::now();
            }
        }
    }

    fn step(&mut self, pid: u32, louder: bool) {
        if !self.visible {
            self.find_sessions();
        }
        let key = apps::who(pid).key();
        let now = Instant::now();
        // One that falls silent while the keys are held must not hand the rest of the way to the main volume.
        let same = self.front.as_ref().is_some_and(|(last, at)| *last == key && now - *at < crate::PEEK);
        if !same {
            self.stepped = self.sessions.iter().any(|s| s.key == key && s.playing).then(|| key.clone());
        }
        let stream = self.stepped.as_ref().and_then(|key| {
            let mut own = self.sessions.iter().filter(|s| s.key == *key);
            own.clone().find(|s| s.playing).or_else(|| own.next())
        });
        self.front = Some((key, now));
        self.steps = self.steps.wrapping_add(1);
        let before = match (stream, &self.main) {
            (Some(s), _) => stream_level(&s.volume),
            (None, Some(main)) => level(&main.volume),
            (None, None) => return,
        };
        if stream.is_none() {
            self.stepped = None;
        }
        let to = before.step(louder);
        let app = self.stepped.clone();
        if before.muted != to.muted {
            self.act(app.clone().map_or(Cmd::MuteMaster(to.muted), |key| Cmd::MuteApp(key, to.muted)));
        }
        self.act(app.map_or(Cmd::Master(to.volume), |key| Cmd::App(key, to.volume)));
    }

    /// Does what the window asked. True when apps must be looked up again.
    fn act(&mut self, cmd: Cmd) -> bool {
        let none = std::ptr::null();
        unsafe {
            match cmd {
                Cmd::Master(v) => {
                    if let Some(m) = &self.main {
                        let _ = m.volume.SetMasterVolumeLevelScalar(v.clamp(0., 1.), none);
                    }
                }
                Cmd::MuteMaster(on) => {
                    if let Some(m) = &self.main {
                        let _ = m.volume.SetMute(on, none);
                    }
                }
                Cmd::MuteMic(on) => {
                    if let Some((_, volume)) = &self.mic {
                        let _ = volume.SetMute(on, none);
                    }
                }
                Cmd::App(key, v) => {
                    for s in self.sessions.iter().filter(|s| s.key == key) {
                        let _ = s.volume.SetMasterVolume(v.clamp(0., 1.), none);
                    }
                    self.keep(&key);
                }
                Cmd::MuteApp(key, on) => {
                    for s in self.sessions.iter().filter(|s| s.key == key) {
                        let _ = s.volume.SetMute(on, none);
                    }
                    self.keep(&key);
                }
                Cmd::Default(id) => {
                    if let Err(error) = set_default(&id) {
                        eprintln!("could not switch output: {error}");
                    }
                    self.devices();
                    return true;
                }
                Cmd::Route(key, id) => {
                    let pids: Vec<u32> = self.sessions.iter().filter(|s| s.key == key).map(|s| s.pid).collect();
                    for pid in pids {
                        if let Err(error) = set_route(pid, id.as_deref()) {
                            eprintln!("could not move the app: {error}");
                        }
                    }
                    self.routes.clear();
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    /// Remembers the volume an app has now.
    fn keep(&mut self, key: &str) {
        if let (Some(memory), Some(s)) = (&mut self.memory, self.sessions.iter().find(|s| s.key == key)) {
            memory.keep(key, stream_level(&s.volume));
        }
    }

    fn devices(&mut self) {
        let _ = self.listen.send(());
        self.outputs = list(&self.enumerator).unwrap_or_default();
        self.main = self.open_main().ok();
        self.mic = unsafe {
            self.enumerator.GetDefaultAudioEndpoint(eCapture, eConsole).and_then(|d| Ok((describe(&d)?, activate(&d)?))).ok()
        };
    }

    fn open_main(&self) -> Result<Main> {
        unsafe {
            let device = self.enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let volume: IAudioEndpointVolume = activate(&device)?;
            let watch: IAudioEndpointVolumeCallback = VolumeWatch(Mutex::new(self.tx.clone())).into();
            volume.RegisterControlChangeNotify(&watch)?;
            Ok(Main { device: describe(&device)?, meter: activate(&device)?, volume, watch })
        }
    }

    fn find_sessions(&mut self) {
        let mut found = vec![];
        let mut known = HashSet::new();
        let main = self.main.as_ref().map(|m| m.device.id.clone()).unwrap_or_default();
        for (device, mm) in &self.outputs {
            let _ = sessions_on(mm, |control| unsafe {
                let system = control.IsSystemSoundsSession() == HRESULT(0);
                // Each output has its own system sounds; one row is enough.
                if control.GetState()? == AudioSessionStateExpired || (system && device.id != main) {
                    return Ok(());
                }
                let pid = control.GetProcessId().unwrap_or(0);
                let key = if system {
                    apps::SYSTEM.to_string()
                } else {
                    let who = self.who.entry(pid).or_insert_with(|| apps::who(pid));
                    if !who.alive() {
                        return Ok(());
                    }
                    who.key()
                };
                let volume: ISimpleAudioVolume = control.cast()?;
                let raw = control.GetSessionInstanceIdentifier()?;
                let id = raw.to_string().unwrap_or_default();
                CoTaskMemFree(Some(raw.0 as _));
                // Only once: after that the app and other mixers may change it.
                if !self.known.contains(&id)
                    && let Some(level) = self.memory.as_ref().and_then(|m| m.get(&key))
                    && !same(level, stream_level(&volume))
                {
                    let _ = volume.SetMasterVolume(level.volume, std::ptr::null());
                    let _ = volume.SetMute(level.muted, std::ptr::null());
                }
                known.insert(id);
                found.push(Session {
                    key,
                    pid,
                    device: device.id.clone(),
                    volume,
                    meter: control.cast().ok(),
                    playing: control.GetState()? == AudioSessionStateActive,
                    control,
                });
                Ok(())
            });
        }
        // A process number can be used again by another program, so forget the ones that are gone.
        self.who.retain(|pid, _| found.iter().any(|s| s.pid == *pid));
        self.sessions = found;
        self.known = known;
    }

    fn peaks(&mut self) {
        let mut apps: HashMap<String, f32> = HashMap::new();
        // Each question to Windows costs time, so silent apps are not asked.
        for s in self.sessions.iter().filter(|s| s.playing) {
            let peak = s.meter.as_ref().and_then(|m| unsafe { m.GetPeakValue().ok() }).unwrap_or(0.);
            let top = apps.entry(s.key.clone()).or_default();
            *top = top.max(peak);
        }
        let master = self.main.as_ref().and_then(|m| unsafe { m.meter.GetPeakValue().ok() }).unwrap_or(0.);
        *self.shared.peaks.lock().unwrap() = Peaks { master, apps };
    }

    fn publish(&mut self) {
        let mut list: Vec<App> = vec![];
        let ids: Vec<(u32, String)> = self.sessions.iter().map(|s| (s.pid, s.key.clone())).collect();
        for (pid, key) in ids {
            if !self.looks.contains_key(&key) {
                let look = match self.who.get(&pid) {
                    Some(who) if key != apps::SYSTEM => who.look(),
                    _ => apps::system_look(),
                };
                self.looks.insert(key.clone(), look);
            }
            if key != apps::SYSTEM {
                self.routes.entry(pid).or_insert_with(|| get_route(pid));
            }
        }
        for s in &mut self.sessions {
            let level = stream_level(&s.volume);
            let playing = unsafe { s.control.GetState() }.is_ok_and(|state| state == AudioSessionStateActive);
            s.playing = playing;
            // One program often has several streams: show the one that plays, or else the one it will use next.
            let route = self.routes.get(&s.pid).cloned().flatten();
            let next = route.as_deref().or(self.main.as_ref().map(|m| m.device.id.as_str())) == Some(&s.device);
            if let Some(app) = list.iter_mut().find(|a| a.key == s.key) {
                if (playing && !app.playing) || (next && playing == app.playing) {
                    (app.level, app.playing) = (level, playing);
                    app.device = s.device.clone();
                    app.route = route;
                }
                continue;
            }
            let (name, icon) = self.looks[&s.key].clone();
            list.push(App {
                system: s.key == apps::SYSTEM,
                key: s.key.clone(),
                name,
                icon,
                level,
                playing,
                device: s.device.clone(),
                route,
            });
        }
        if let Some(memory) = &mut self.memory {
            // The app itself or another mixer changed one that is remembered.
            for app in &list {
                if memory.get(&app.key).is_some() {
                    memory.keep(&app.key, app.level);
                }
            }
        }
        // Hidden, nobody looks after the apps. The old list is closer to the truth than none.
        if !self.visible && self.sessions.is_empty() {
            list = self.shared.snap.lock().unwrap().apps.clone();
        }
        let snap = Snap {
            steps: self.steps,
            stepped: self.stepped.clone(),
            outputs: self.outputs.iter().map(|(d, _)| d.clone()).collect(),
            output: self.main.as_ref().map(|m| m.device.clone()),
            master: self.main.as_ref().map(|m| level(&m.volume)).unwrap_or_default(),
            mic: self.mic.as_ref().map(|(d, v)| (d.clone(), level(v))),
            apps: list,
        };
        *self.shared.snap.lock().unwrap() = snap;
        (self.changed)();
    }
}

fn stream_level(volume: &ISimpleAudioVolume) -> Level {
    unsafe {
        Level { volume: volume.GetMasterVolume().unwrap_or(1.), muted: volume.GetMute().map(|m| m.as_bool()).unwrap_or(false) }
    }
}

fn level(volume: &IAudioEndpointVolume) -> Level {
    unsafe {
        Level {
            volume: volume.GetMasterVolumeLevelScalar().unwrap_or(0.),
            muted: volume.GetMute().map(|m| m.as_bool()).unwrap_or(false),
        }
    }
}

fn activate<T: Interface>(device: &IMMDevice) -> Result<T> {
    unsafe { device.Activate(CLSCTX_ALL, None) }
}

fn list(enumerator: &IMMDeviceEnumerator) -> Result<Vec<(Device, IMMDevice)>> {
    unsafe {
        let all = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let mut out = vec![];
        for i in 0..all.GetCount()? {
            let device = all.Item(i)?;
            if let Ok(d) = describe(&device) {
                out.push((d, device));
            }
        }
        tell_apart(&mut out.iter_mut().map(|(d, mm)| (d, interface_name(mm))).collect::<Vec<_>>());
        out.sort_by_key(|(d, _)| d.name.to_lowercase());
        Ok(out)
    }
}

fn describe(device: &IMMDevice) -> Result<Device> {
    unsafe {
        let raw = device.GetId()?;
        let id = raw.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw.0 as _));
        let store = device.OpenPropertyStore(STGM_READ)?;
        let text = |key: &PROPERTYKEY| store.GetValue(key).map(|v| v.to_string()).unwrap_or_default();
        let short = text(&PKEY_Device_DeviceDesc);
        let name = if short.is_empty() { text(&PKEY_Device_FriendlyName) } else { short };
        let form = store.GetValue(&PKEY_AudioEndpoint_FormFactor).ok().and_then(|v| u32::try_from(&v).ok());
        let kind = match form {
            // This part of Windows brings only the call side of Bluetooth headsets.
            _ if text(&PKEY_Device_EnumeratorName).eq_ignore_ascii_case("BTHHFENUM") => Kind::Calls,
            Some(3 | 5) => Kind::Headphones,
            Some(9) => Kind::Screen,
            _ => Kind::Speakers,
        };
        Ok(Device { id, name, kind })
    }
}

/// `PKEY_DeviceInterface_FriendlyName`, which the crate does not have.
const BELONGS_TO: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x026e516e_b814_414b_83cd_856d6fef4822), pid: 2 };

/// What an output belongs to, such as the model of a headset.
fn interface_name(device: &IMMDevice) -> String {
    let read = || unsafe {
        let store = device.OpenPropertyStore(STGM_READ)?;
        Ok(store.GetValue(&BELONGS_TO)?.to_string())
    };
    let name: Result<String> = read();
    name.unwrap_or_default()
}

/// Windows calls many outputs just "Headphones". Those that share a name also get that of what they belong to.
fn tell_apart(outputs: &mut [(&mut Device, String)]) {
    let names: Vec<String> = outputs.iter().map(|(d, _)| d.name.clone()).collect();
    for (device, belongs) in outputs {
        if !belongs.is_empty() && names.iter().filter(|n| **n == device.name).count() > 1 {
            device.name = format!("{} ({belongs})", device.name);
        }
        if device.kind == Kind::Calls {
            device.name += ", for calls";
        }
    }
}

/// Tells about each program that begins to use sound. Windows calls back only in an apartment for many threads,
/// so this has a thread of its own, which sleeps.
fn listen(tx: Sender<Cmd>) -> Sender<()> {
    let (again, asked) = channel::<()>();
    let _ = std::thread::Builder::new().name("new sounds".into()).spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let told: IAudioSessionNotification = SessionWatch(Mutex::new(tx.clone())).into();
        let mut managers: Vec<IAudioSessionManager2> = vec![];
        while asked.recv().is_ok() {
            while asked.try_recv().is_ok() {}
            for old in managers.drain(..) {
                let _ = old.UnregisterSessionNotification(&told);
            }
            let _ = (|| -> Result<()> {
                let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                let all = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
                // An output that refuses, or is just being unplugged, must not keep us from the others.
                let hear = |i| -> Result<IAudioSessionManager2> {
                    let manager: IAudioSessionManager2 = activate(&all.Item(i)?)?;
                    manager.RegisterSessionNotification(&told)?;
                    // Windows begins to tell only after it was asked for the list.
                    manager.GetSessionEnumerator()?.GetCount()?;
                    Ok(manager)
                };
                managers.extend((0..all.GetCount()?).filter_map(|i| hear(i).ok()));
                Ok(())
            })();
            // Something may have begun in between.
            let _ = tx.send(Cmd::Started);
        }
    });
    again
}

#[implement(IAudioSessionNotification)]
struct SessionWatch(Mutex<Sender<Cmd>>);

impl IAudioSessionNotification_Impl for SessionWatch_Impl {
    fn OnSessionCreated(&self, _: Ref<IAudioSessionControl>) -> Result<()> {
        let _ = self.0.lock().unwrap().send(Cmd::Started);
        Ok(())
    }
}

fn sessions_on(device: &IMMDevice, mut each: impl FnMut(IAudioSessionControl2) -> Result<()>) -> Result<()> {
    unsafe {
        let manager: IAudioSessionManager2 = activate(device)?;
        let all = manager.GetSessionEnumerator()?;
        for i in 0..all.GetCount()? {
            if let Ok(control) = all.GetSession(i).and_then(|c| c.cast()) {
                let _ = each(control);
            }
        }
    }
    Ok(())
}

#[implement(IMMNotificationClient)]
struct DeviceWatch(Mutex<Sender<Cmd>>);

impl DeviceWatch {
    fn tell(&self) -> Result<()> {
        let _ = self.0.lock().unwrap().send(Cmd::Devices);
        Ok(())
    }
}

impl IMMNotificationClient_Impl for DeviceWatch_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.tell()
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.tell()
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.tell()
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        self.tell()
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeWatch(Mutex<Sender<Cmd>>);

impl IAudioEndpointVolumeCallback_Impl for VolumeWatch_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        let _ = self.0.lock().unwrap().send(Cmd::Changed);
        Ok(())
    }
}

// ---- Two parts of Windows that have no public documentation. Sound settings uses them itself.

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn a(&self) -> HRESULT;
    fn b(&self) -> HRESULT;
    fn c(&self) -> HRESULT;
    fn d(&self) -> HRESULT;
    fn e(&self) -> HRESULT;
    fn f(&self) -> HRESULT;
    fn g(&self) -> HRESULT;
    fn h(&self) -> HRESULT;
    fn i(&self) -> HRESULT;
    fn j(&self) -> HRESULT;
    fn set_default(&self, id: PCWSTR, role: ERole) -> HRESULT;
}

/// Makes an output the default, for everything but calls.
fn set_default(id: &str) -> Result<()> {
    const CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    unsafe {
        let policy: IPolicyConfig = CoCreateInstance(&CLIENT, None, CLSCTX_ALL)?;
        let id = HSTRING::from(id);
        policy.set_default(PCWSTR(id.as_ptr()), eConsole).ok()?;
        policy.set_default(PCWSTR(id.as_ptr()), eMultimedia).ok()
    }
}

/// Windows 11. The first 3 belong to every WinRT interface, the next 19 are not used.
#[interface("ab3d4648-e242-459f-b02f-541c70306324")]
unsafe trait IAudioPolicyConfigFactory: IUnknown {
    fn i1(&self) -> HRESULT;
    fn i2(&self) -> HRESULT;
    fn i3(&self) -> HRESULT;
    fn n1(&self) -> HRESULT;
    fn n2(&self) -> HRESULT;
    fn n3(&self) -> HRESULT;
    fn n4(&self) -> HRESULT;
    fn n5(&self) -> HRESULT;
    fn n6(&self) -> HRESULT;
    fn n7(&self) -> HRESULT;
    fn n8(&self) -> HRESULT;
    fn n9(&self) -> HRESULT;
    fn n10(&self) -> HRESULT;
    fn n11(&self) -> HRESULT;
    fn n12(&self) -> HRESULT;
    fn n13(&self) -> HRESULT;
    fn n14(&self) -> HRESULT;
    fn n15(&self) -> HRESULT;
    fn n16(&self) -> HRESULT;
    fn n17(&self) -> HRESULT;
    fn n18(&self) -> HRESULT;
    fn n19(&self) -> HRESULT;
    fn set_route(&self, pid: u32, flow: EDataFlow, role: ERole, id: *mut core::ffi::c_void) -> HRESULT;
    fn get_route(&self, pid: u32, flow: EDataFlow, role: ERole, id: *mut *mut core::ffi::c_void) -> HRESULT;
}

const ROUTE_START: &str = r"\\?\SWD#MMDEVAPI#";
const ROUTE_END: &str = "#{e6327cad-dcec-4949-ae8a-991e976a79d2}";

fn wrap(id: &str) -> String {
    format!("{ROUTE_START}{id}{ROUTE_END}")
}

fn unwrap(route: &str) -> Option<String> {
    let id = route.strip_prefix(ROUTE_START).unwrap_or(route);
    let id = id.strip_suffix(ROUTE_END).unwrap_or(id);
    (!id.is_empty()).then(|| id.to_string())
}

/// Windows 10 has the same functions in the same order under another id.
const WINDOWS_10: GUID = GUID::from_u128(0x2a59116d_6c4f_45e0_a74f_707e3fef9258);

fn router() -> Result<IAudioPolicyConfigFactory> {
    unsafe {
        let factory: IUnknown = RoGetActivationFactory(&HSTRING::from("Windows.Media.Internal.AudioPolicyConfig"))?;
        factory.cast().or_else(|_| {
            let mut found = std::ptr::null_mut();
            factory.query(&WINDOWS_10, &mut found).ok()?;
            Ok(IAudioPolicyConfigFactory::from_raw(found))
        })
    }
}

fn set_route(pid: u32, id: Option<&str>) -> Result<()> {
    let route = id.map(|id| HSTRING::from(wrap(id))).unwrap_or_default();
    let raw = unsafe { std::mem::transmute_copy::<HSTRING, *mut core::ffi::c_void>(&route) };
    let router = router()?;
    unsafe {
        router.set_route(pid, eRender, eMultimedia, raw).ok()?;
        router.set_route(pid, eRender, eConsole, raw).ok()
    }
}

fn get_route(pid: u32) -> Option<String> {
    let mut raw = std::ptr::null_mut();
    unsafe {
        router().ok()?.get_route(pid, eRender, eMultimedia, &mut raw).ok().ok()?;
        let route: HSTRING = std::mem::transmute(raw);
        unwrap(&route.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_keeps_the_output_id() {
        let id = "{0.0.0.00000000}.{abc}";
        assert_eq!(unwrap(&wrap(id)).as_deref(), Some(id));
        assert_eq!(unwrap(""), None);
    }

    #[test]
    fn outputs_with_the_same_name_can_be_told_apart() {
        let device = |name: &str, kind| Device { id: name.into(), name: name.into(), kind };
        let mut all = [
            (device("Headphones", Kind::Headphones), "WH-1000"),
            (device("Headphones", Kind::Headphones), "Realtek"),
            (device("Headset", Kind::Calls), "WH-1000 Hands-Free"),
            (device("Speakers", Kind::Speakers), "Realtek"),
        ];
        tell_apart(&mut all.iter_mut().map(|(d, n)| (d, n.to_string())).collect::<Vec<_>>());
        let names: Vec<&str> = all.iter().map(|(d, _)| d.name.as_str()).collect();
        assert_eq!(names, ["Headphones (WH-1000)", "Headphones (Realtek)", "Headset, for calls", "Speakers"]);
    }

    /// Needs a sound output, so it runs only when asked: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn this_windows_lets_a_program_choose_its_output() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).unwrap();
            let (device, mm) = list(&all).unwrap().remove(0);
            let id = device.id;
            // Windows only knows programs that have a sound stream. This one stays silent.
            let stream: IAudioClient = mm.Activate(CLSCTX_ALL, None).unwrap();
            let format = stream.GetMixFormat().unwrap();
            stream.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 1_000_000, 0, format, None).unwrap();
            let me = std::process::id();
            set_route(me, Some(&id)).unwrap();
            let chosen = get_route(me);
            set_route(me, None).unwrap();
            assert_eq!(chosen.map(|c| c.to_lowercase()), Some(id.to_lowercase()));
            assert_eq!(get_route(me), None);
        }
    }
}
