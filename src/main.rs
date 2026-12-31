#![windows_subsystem = "windows"]
//! Swell: a small volume mixer for the Windows tray.

mod apps;
mod audio;
mod draw;
mod install;
mod memory;
mod notes;
mod pace;
mod settings;
mod tray;
mod ui;
mod update;

use audio::{Cmd, Shared};
use draw::{Gfx, MARGIN};
use pace::Pace;
use settings::{Accent, Change, Keys, Look, SHORTCUTS, Settings, Which};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use tray::Heard;
use ui::{Action, Key, Link, Page, Search, Spring, View, WIDTH};
use windows::System::DispatcherQueueController;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

/// Copies that are being worked on run beside the real one, with settings of their own.
const CLASS: PCWSTR = if cfg!(debug_assertions) { w!("SwellFlyoutDev") } else { w!("SwellFlyout") };
const WM_SNAP: u32 = WM_APP + 1;
const WM_TOGGLE: u32 = WM_APP + 2;
const STARTING: PCWSTR = if cfg!(debug_assertions) { w!("SwellStartsDev") } else { w!("SwellStarts") };
const WM_TRAY: u32 = WM_APP + 3;
const WM_NEWS: u32 = WM_APP + 4;
const WM_INSTALL: u32 = WM_APP + 5;

/// How long the volume stays on the screen after a shortcut.
pub const PEEK: Duration = Duration::from_millis(1500);

/// Swell is about to end. Windows hands out the end only after everything else that waits, so a click that was made in the
/// meantime would open the menu again, and the open menu would keep Swell running.
static LEAVING: AtomicBool = AtomicBool::new(false);

enum Click {
    Nothing,
    Update,
    News,
}

struct Program {
    window: HWND,
    gfx: Gfx,
    /// Drawing could not be started again yet.
    lost: bool,
    _queue: DispatcherQueueController,
    view: View,
    sound: Sender<Cmd>,
    shared: Shared,
    tray: tray::Tray,
    /// 0 is hidden and 1 is open.
    shown: Spring,
    open: bool,
    /// It only shows the volume after a shortcut, until then. It never takes the keyboard.
    peek: bool,
    until: Instant,
    /// How many steps of the app in front were already shown.
    steps: u32,
    closed: Instant,
    /// Where the mouse was pressed when that closed it.
    pressed: Option<POINT>,
    last: Instant,
    pace: Pace,
    /// When it last made sure that nothing covers it.
    raised: Instant,
    dirty: bool,
    scale: f32,
    size: (i32, i32),
    /// The point it opened over.
    at: POINT,
    /// The shortcuts Windows was asked for.
    armed: [u32; SHORTCUTS.len()],
    /// The last key on the icon.
    keyed: Instant,
    /// Windows let us take the keyboard, so it will also tell us when we lose it.
    active: bool,
    /// The last message next to the icon offered an update, so a click on it means yes.
    /// What a click on the last message does.
    click: Click,
}

thread_local! {
    static PROGRAM: RefCell<Option<Program>> = const { RefCell::new(None) };
}

static GLASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Whether Windows can show what is behind the flyout.
pub fn glass() -> bool {
    GLASS.get().is_some_and(|g| *g)
}

fn with<T>(f: impl FnOnce(&mut Program) -> T) -> Option<T> {
    // Windows can call the window again while it is still busy with an earlier call.
    PROGRAM.with(|p| p.try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f)))
}

fn leave() {
    LEAVING.store(true, Relaxed);
    unsafe {
        // An open menu swallows the end.
        let _ = EndMenu();
        PostQuitMessage(0);
    }
}

/// Copying can take some seconds, because a virus scanner looks at the new file first. Clicks don't count until it is done.
fn install_here() {
    if LEAVING.swap(true, Relaxed) {
        return;
    }
    with(|p| p.hide());
    match install::from_menu() {
        true => leave(),
        false => LEAVING.store(false, Relaxed),
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--version"] => {
            println!("Swell {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        ["--take-over", pid, version] => {
            if let (Ok(pid), Ok(version)) = (pid.parse(), version.parse()) {
                update::take_over(CLASS, pid, version);
            }
            return Ok(());
        }
        ["--install"] => return install::install().map_err(|why| Error::new(E_FAIL, why)),
        ["--uninstall", ref more @ ..] => {
            install::uninstall(more == ["--quiet"]);
            return Ok(());
        }
        // Installed from the menu of a copy that is still running.
        ["--installed", pid] => {
            pid.parse().ok().map(update::wait_for);
        }
        _ => {}
    }
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if std::env::args().any(|a| a == "--list") {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            print!("{}", audio::report());
            return Ok(());
        }
        // Copies that are being worked on don't install themselves. This comes before the look for a running one,
        // because a newer download may have to replace that.
        if !cfg!(debug_assertions) && install::at_start(!tray::started_before()) {
            return Ok(());
        }
        // Two that start at the same moment must not both find nobody. This lasts until the window is there.
        // Without it Swell starts all the same, such as beside one that an administrator started.
        let turn = CreateMutexW(None, false, STARTING).unwrap_or_default();
        WaitForSingleObject(turn, 10_000);
        // Starting it a second time opens the flyout of the one that already runs.
        if let Ok(other) = FindWindowW(CLASS, None) {
            let mut pid = 0;
            GetWindowThreadProcessId(other, Some(&mut pid));
            let _ = AllowSetForegroundWindow(pid);
            return PostMessageW(Some(other), WM_TOGGLE, WPARAM(0), LPARAM(0));
        }
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: instance,
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        });
        let window = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS,
            w!("Swell"),
            WS_POPUP,
            0,
            0,
            10,
            10,
            None,
            None,
            Some(instance),
            None,
        )?;
        let _ = ReleaseMutex(turn);
        let _ = CloseHandle(turn);
        let on = BOOL(1);
        let accepted = DwmSetWindowAttribute(window, DWMWA_USE_HOSTBACKDROPBRUSH, &on as *const _ as _, 4).is_ok();
        // Windows 10 has no blur for this kind of window.
        let glass = accepted && tray::windows_11();
        let _ = GLASS.set(glass);
        let square = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, &square as *const _ as _, 4);

        let handle = window.0 as usize;
        let (sound, shared) = audio::start(tray::remembers(), move || {
            let _ = PostMessageW(Some(HWND(handle as _)), WM_SNAP, WPARAM(0), LPARAM(0));
        });
        let queue = draw::queue()?;
        let gfx = Gfx::new(window, (100, 100), 1.)?;
        let tray = tray::Tray::new(window, WM_TRAY);
        PROGRAM.set(Some(Program {
            window,
            gfx,
            lost: false,
            _queue: queue,
            view: View::new(ui::theme(false, None, glass)),
            sound,
            shared,
            tray,
            shown: Spring::at(0.),
            open: false,
            peek: false,
            until: Instant::now(),
            steps: 0,
            closed: Instant::now() - Duration::from_secs(1),
            pressed: None,
            last: Instant::now(),
            pace: Pace::default(),
            raised: Instant::now(),
            dirty: false,
            scale: 1.,
            size: (100, 100),
            at: POINT::default(),
            armed: Default::default(),
            keyed: Instant::now(),
            active: false,
            click: Click::Nothing,
        }));
        with(|p| {
            p.view.settings = Settings::load();
            p.arm();
            p.icon();
            let news = update::begin();
            install::refresh();
            let first = tray::first_start();
            if args.first().is_some_and(|a| a == "--installed") {
                p.tray.say("Swell is installed", "It starts with Windows. You can delete the file you downloaded.");
            } else if first {
                p.tray.say("Swell is here", "It starts with Windows. You can change that in its settings.");
            } else if let Some((title, text, changed)) = news {
                p.click = if changed { Click::News } else { Click::Nothing };
                p.tray.say(&title, text);
            }
        });
        // Copies that are being worked on don't replace themselves.
        if !cfg!(debug_assertions) {
            update::watch(teller(window));
        }
        if std::env::args().any(|a| a == "--open") {
            let _ = PostMessageW(Some(window), WM_TOGGLE, WPARAM(0), LPARAM(0));
        }
        if std::env::args().any(|a| a == "--settings") {
            open_page(window, Page::Settings);
        }
        if std::env::args().any(|a| a == "--news") {
            open_page(window, Page::News);
        }

        let mut message = MSG::default();
        loop {
            if with(|p| p.open || p.shown.x > 0.).unwrap_or(false) {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    if message.message == WM_QUIT {
                        break;
                    }
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
                if message.message == WM_QUIT {
                    break;
                }
                // Drawing waits for the screen. With nothing to draw, wait here instead.
                if !with(Program::frame).unwrap_or(false) {
                    MsgWaitForMultipleObjects(None, false, 15, QS_ALLINPUT);
                }
            } else {
                if !GetMessageW(&mut message, None, 0, 0).as_bool() {
                    break;
                }
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        PROGRAM.set(None);
        Ok(())
    }
}

impl Program {
    /// Opens over the point that was clicked, on that screen. `peek`: only the volume, for a moment.
    fn show(&mut self, at: POINT, peek: bool) {
        (self.at, self.peek) = (at, peek);
        self.view.settings = Settings::load();
        self.dress();
        let mut motion = BOOL(1);
        unsafe {
            let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut motion as *mut _ as _), Default::default());
        }
        let weak = self.gfx.software || pace::saving();
        self.pace = Pace::start(weak);
        self.view.motion = motion.as_bool() && !weak;
        let (left, top) = self.measure();
        let snap = self.shared.snap.lock().unwrap().clone();
        self.view.open(snap, if peek { Page::Peek } else { Page::Mixer });
        if update::busy() {
            self.view.search = Search::Installing;
        }
        if !peek {
            let _ = self.sound.send(Cmd::Show);
        }
        self.open = true;
        // Coming back while it still fades, it goes on from there.
        self.shown = Spring::at(self.shown.x.clamp(0.001, 0.6));
        self.shown.to = 1.;
        self.last = Instant::now() - Duration::from_millis(16);
        self.dirty = true;
        self.draw();
        self.put(left, top);
    }

    /// The theme and colour from the settings.
    fn dress(&mut self) {
        let light = match self.view.settings.look {
            Look::Windows => tray::light_apps(),
            Look::Light => true,
            Look::Dark => false,
        };
        let accent = match self.view.settings.accent {
            Accent::Swell => None,
            Accent::Windows => tray::accent(),
            Accent::Own(rgb) => Some(rgb),
        };
        self.view.theme = ui::theme(light, accent, glass() && tray::see_through());
    }

    fn put(&self, left: i32, top: i32) {
        let how = if self.peek { SWP_SHOWWINDOW | SWP_NOACTIVATE } else { SWP_SHOWWINDOW };
        unsafe {
            let _ = SetWindowPos(self.window, Some(HWND_TOPMOST), left, top, self.size.0, self.size.1, how);
        }
    }

    /// Fits the window to that screen and the size from the settings. Gives its place.
    fn measure(&mut self) -> (i32, i32) {
        let at = self.at;
        unsafe {
            let monitor = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
            let mut about = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(monitor, &mut about);
            let (mut dpi, mut same) = (96, 96);
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
            self.scale = dpi as f32 / 96. * self.view.settings.size.scale();
            let list = |r: RECT| [r.left, r.top, r.right, r.bottom];
            let free = (about.rcWork.bottom - about.rcWork.top) as f32 / self.scale;
            self.view.max_height = if self.peek { ui::PEEK } else { (free - 90.).min(680.) };
            let scale = self.scale;
            let px = |v: f32| (v * scale).round() as i32;
            let size = (px(WIDTH + MARGIN * 2.), px(self.view.max_height + MARGIN * 2.));
            let (x, y) =
                ui::place(at.x, (px(WIDTH), px(self.view.max_height)), list(about.rcMonitor), list(about.rcWork), self.scale);

            self.size = size;
            let fitted = self.gfx.fit((size.0 as u32, size.1 as u32), self.scale);
            self.recover(fitted);
            (x - px(MARGIN), y - px(MARGIN))
        }
    }

    fn hide(&mut self) {
        if self.open {
            self.open = false;
            if !self.peek {
                self.closed = Instant::now();
                self.pressed = main_button_down().then(mouse);
            }
            self.shown.to = 0.;
            self.view.up();
            self.view.listening = None;
            self.arm();
            let _ = self.sound.send(Cmd::Hide);
        }
    }

    /// Where the flyout is inside the window. It grows upwards.
    fn panel(&self) -> ui::Rect {
        let h = self.view.height();
        ui::rect(MARGIN, self.size.1 as f32 / self.scale - MARGIN - h, WIDTH, h)
    }

    /// The next picture, when it is time for one. False when there was nothing to do.
    fn frame(&mut self) -> bool {
        let over = match self.peek {
            true => Instant::now() > self.until && !self.view.dragging(),
            false => !self.active && self.clicked_outside(),
        };
        if self.open && over {
            self.hide();
        }
        !(pace::calm() && self.last.elapsed() < pace::EASY) && self.draw()
    }

    /// Draws when something changed. False when there was nothing to do.
    fn draw(&mut self) -> bool {
        if self.lost {
            self.recover(Err(Error::empty()));
            if self.lost {
                // Windows may need a moment.
                std::thread::sleep(Duration::from_millis(50));
            }
        }
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        if self.open && self.raised.elapsed() > Duration::from_millis(200) {
            self.raised = Instant::now();
            self.stay_on_top();
        }
        if self.shown.moving() {
            self.shown.step(dt, if self.open { 24. } else { 38. });
            if !self.view.motion {
                self.shown = Spring::at(self.shown.to);
            }
            if !self.open && self.shown.x < 0.02 {
                self.shown = Spring::at(0.);
                unsafe {
                    let _ = ShowWindow(self.window, SW_HIDE);
                }
                return true;
            }
            let posed = self.gfx.pose(self.shown.x);
            self.recover(posed);
            self.dirty = true;
        }
        // A copy, so the sound thread never waits for the screen.
        let peaks = self.shared.peaks.lock().unwrap().clone();
        let sounding = self.open && (peaks.master > 0.0005 || peaks.apps.values().any(|p| *p > 0.0005));
        if !self.dirty && !sounding {
            return false;
        }
        let panel = self.panel();
        let theme = self.view.theme;
        let view = &mut self.view;
        let mut moving = false;
        let began = Instant::now();
        let painted = self.gfx.paint(panel, &theme, |g| moving = view.frame(dt, &peaks, g));
        self.pace.saw(began.elapsed());
        self.recover(painted);
        // After the last sound the meters still have to fall.
        self.dirty = moving || sounding || self.shown.moving();
        true
    }

    /// Other programs can also be always on top, and the last one to say so wins. Shells that cover the whole screen do it
    /// again and again, so this looks for a window above the flyout as long as it is open.
    fn stay_on_top(&self) {
        unsafe {
            let mut mine = RECT::default();
            let _ = GetWindowRect(self.window, &mut mine);
            let mut above = GetWindow(self.window, GW_HWNDPREV);
            while let Ok(other) = above {
                let (mut theirs, mut both) = (RECT::default(), RECT::default());
                let _ = GetWindowRect(other, &mut theirs);
                if IsWindowVisible(other).as_bool() && IntersectRect(&mut both, &mine, &theirs).as_bool() {
                    let still = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                    let _ = SetWindowPos(self.window, Some(HWND_TOP), 0, 0, 0, 0, still);
                    return;
                }
                above = GetWindow(other, GW_HWNDPREV);
            }
        }
    }

    /// Starts the drawing again after a graphics driver update or crash.
    fn recover(&mut self, result: Result<()>) {
        let Err(error) = result else { return };
        eprintln!("drawing: {error}");
        self.gfx.let_go();
        let made = Gfx::new(self.window, (self.size.0 as u32, self.size.1 as u32), self.scale);
        self.lost = made.is_err();
        match made {
            Ok(gfx) => {
                self.gfx = gfx;
                let _ = self.gfx.pose(self.shown.x);
                self.dirty = true;
            }
            Err(error) => eprintln!("drawing again: {error}"),
        }
    }

    fn clicked_outside(&self) -> bool {
        unsafe { main_button_down() && WindowFromPoint(mouse()) != self.window && self.shown.x > 0.5 }
    }

    fn icon(&mut self) {
        if let Some(version) = update::offered() {
            self.view.offer(version.to_string(), &update::notes());
        }
        let snap = self.shared.snap.lock().unwrap().clone();
        let text = match &snap.output {
            Some(d) if snap.master.muted => format!("Swell: muted - {}", d.name),
            Some(d) => format!("Swell: {}% - {}", (snap.master.volume * 100.).round(), d.name),
            None => "Swell: no sound output".into(),
        };
        let text = match update::offered() {
            Some(version) => format!("{text}\nSwell {version} is here. Right-click to update"),
            None => text,
        };
        let heard = snap.output.is_some() && !snap.master.muted;
        let volume = heard.then_some(snap.master.volume);
        if let Err(error) = self.tray.set(&self.gfx, volume, &text) {
            // While the flyout is closed, nothing else would notice that drawing has to start again.
            self.recover(Err(error));
            let _ = self.tray.set(&self.gfx, volume, &text);
        }
    }

    fn act(&mut self, actions: Vec<Action>) {
        if !actions.is_empty() {
            self.until = Instant::now() + PEEK;
        }
        for action in actions {
            match action {
                Action::Sound(cmd) => {
                    let _ = self.sound.send(cmd);
                }
                Action::Change(change) => self.changed(change),
                Action::Link(Link::Update) if update::offered().is_some() => update::install(teller(self.window)),
                Action::Link(Link::Update) => update::look_now(teller(self.window)),
                // Not from here, because installing may ask something, and this program is still in use.
                Action::Link(Link::Install) => unsafe {
                    let _ = PostMessageW(Some(self.window), WM_INSTALL, WPARAM(0), LPARAM(0));
                },
                Action::Link(link) => {
                    self.hide();
                    open_settings(match link {
                        Link::Mixer => w!("ms-settings:apps-volume"),
                        Link::Sound => w!("ms-settings:sound"),
                        _ => update::PAGE,
                    });
                }
                Action::Close => self.hide(),
            }
        }
        self.arm();
        self.dirty = true;
    }

    fn changed(&mut self, change: Change) {
        settings::keep(&change);
        match change {
            Change::Remember(on) => {
                let _ = self.sound.send(Cmd::Remember(on));
            }
            Change::Look(_) | Change::Accent(_) => self.dress(),
            Change::Size(_) => {
                let (left, top) = self.measure();
                self.dirty = true;
                self.draw();
                self.put(left, top);
            }
            _ => {}
        }
    }

    /// Gives Windows the shortcuts from the settings. While new keys are chosen it takes them back, or they would act.
    fn arm(&mut self) {
        for which in SHORTCUTS {
            let at = which as usize;
            let code = if self.view.listening.is_some() { 0 } else { self.view.settings.keys[at].code };
            if self.armed[at] == code {
                continue;
            }
            self.armed[at] = code;
            unsafe {
                let _ = UnregisterHotKey(Some(self.window), at as i32 + 1);
                if code != 0 {
                    let held = HOT_KEY_MODIFIERS(code >> 16);
                    // Held down, the volume goes on, but opening and muting happen once.
                    let steps = !matches!(which, Which::Open | Which::Mute);
                    let held = if steps { held } else { held | MOD_NOREPEAT };
                    let given = RegisterHotKey(Some(self.window), at as i32 + 1, held, code & 0xFFFF);
                    self.view.taken[at] = given.is_err();
                }
            }
        }
    }

    /// The next keys for a shortcut. False when none is being chosen.
    fn listen(&mut self, key: u16) -> bool {
        let Some(which) = self.view.listening else { return false };
        let code = settings::with_held(key);
        if settings::only_held(key) {
            return true;
        }
        if settings::usable(code) {
            self.view.listening = None;
            let actions = self.view.change(Change::Keys(which, Keys { code, name: settings::name_of(code) }));
            self.act(actions);
        } else if VIRTUAL_KEY(key) == VK_ESCAPE {
            self.view.listening = None;
            self.act(vec![]);
        } else {
            self.view.wrong_keys = true;
            self.dirty = true;
        }
        true
    }

    fn told_twice(&mut self) -> bool {
        std::mem::replace(&mut self.keyed, Instant::now()).elapsed() < Duration::from_millis(200)
    }

    /// Shows the volume next to the tray, unless the flyout is open. Without an output there is nothing to show.
    fn show_volume(&mut self) -> bool {
        let any = self.shared.snap.lock().unwrap().output.is_some();
        if any && !self.open {
            self.active = false;
            self.show(tray_corner(), true);
        }
        self.until = Instant::now() + PEEK;
        any
    }

    /// The sound thread knows by now which volume it changed for the shortcut.
    fn show_step(&mut self) {
        let (steps, app) = {
            let snap = self.shared.snap.lock().unwrap();
            (snap.steps, snap.stepped.clone())
        };
        if std::mem::replace(&mut self.steps, steps) == steps {
            return;
        }
        let new = !self.open || self.view.front.is_none();
        if !self.show_volume() {
            return;
        }
        if new && app.is_some() && self.peek {
            // Its streams and its level, until the small window closes.
            let _ = self.sound.send(Cmd::Show);
        }
        self.view.front = app;
        self.dirty = true;
    }

    fn pressed_keys(&mut self, which: Which) {
        if let Which::AppLouder | Which::AppQuieter = which {
            let _ = self.sound.send(Cmd::Step(apps::in_front(), which == Which::AppLouder));
            return;
        }
        self.view.front = None;
        if !self.show_volume() {
            return;
        }
        match which {
            Which::Mute => self.mute_everything(),
            _ => {
                let actions = self.view.nudge(which == Which::Louder);
                self.act(actions);
            }
        }
    }

    fn mute_everything(&mut self) {
        let muted = self.shared.snap.lock().unwrap().master.muted;
        self.act(vec![Action::Sound(Cmd::MuteMaster(!muted))]);
    }

    fn point(&self, l: LPARAM) -> (f32, f32) {
        let panel = self.panel();
        let (x, y) = ((l.0 & 0xFFFF) as i16 as f32, (l.0 >> 16 & 0xFFFF) as i16 as f32);
        (x / self.scale - panel.x, y / self.scale - panel.y)
    }

    fn inside(&self, (x, y): (f32, f32)) -> bool {
        (0. ..WIDTH).contains(&x) && (0. ..self.view.height()).contains(&y)
    }
}

fn mouse() -> POINT {
    let mut at = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut at);
    }
    at
}

/// Someone may have swapped the buttons of the mouse. Windows asks and presses by the button itself.
fn swapped() -> bool {
    unsafe { GetSystemMetrics(SM_SWAPBUTTON) != 0 }
}

fn main_button_down() -> bool {
    let button = if swapped() { VK_RBUTTON } else { VK_LBUTTON };
    unsafe { GetAsyncKeyState(button.0 as i32) < 0 }
}

/// Presses the main button where the mouse is now. After a quick click it has already been let go, and that must follow,
/// or Windows goes on as if it were held.
fn press() {
    let (down, up) =
        if swapped() { (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP) } else { (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP) };
    let held = main_button_down();
    unsafe {
        mouse_event(down, 0, 0, 0, 0);
        if !held {
            mouse_event(up, 0, 0, 0, 0);
        }
    }
}

/// Tells the window from another thread that there is news about updates.
fn teller(window: HWND) -> impl Fn() + Send + 'static {
    let handle = window.0 as usize;
    move || unsafe {
        let _ = PostMessageW(Some(HWND(handle as _)), WM_NEWS, WPARAM(0), LPARAM(0));
    }
}

fn hear(news: update::News) {
    use update::News::*;
    let click = if matches!(news, Here(_)) { Click::Update } else { Click::Nothing };
    let search = match &news {
        Here(_) | Installed => Search::Rest,
        Newest => Search::Newest,
        Silence => Search::Silence,
        Failed(why) => Search::Failed(why.clone()),
    };
    let (title, text) = match news {
        Here(version) => (format!("Swell {version} is here"), "Click here to update. It takes a few seconds.".into()),
        Newest => ("Swell is up to date".into(), format!("{} is the newest version.", update::Version::own())),
        Silence => ("No answer about updates".into(), "GitHub can't be reached. Try again later.".into()),
        Installed => return leave(),
        Failed(why) => ("The update did not work".into(), format!("{why} You still have the version from before.")),
    };
    with(|p| {
        // The page with the changes answers by itself.
        if p.open && p.view.page() == Page::News {
            p.view.search = search;
            p.dirty = true;
            return;
        }
        p.click = click;
        p.tray.say(&title, &text);
    });
}

fn open_settings(what: PCWSTR) {
    unsafe {
        ShellExecuteW(None, w!("open"), what, None, None, SW_SHOWNORMAL);
    }
}

/// Updates, on the page that shows how far it is.
fn update_here(window: HWND) {
    update::install(teller(window));
    open_page(window, Page::News);
    with(|p| {
        p.view.step = update::step();
        p.view.search = if update::busy() { Search::Installing } else { Search::Rest };
    });
}

/// Opens the flyout with one of its further pages.
fn open_page(window: HWND, page: Page) {
    if with(|p| p.open && !p.peek) == Some(false) {
        with(|p| (p.closed, p.pressed) = (Instant::now() - Duration::from_secs(1), None));
        toggle(window, None);
    }
    with(|p| {
        p.view.turn_to(page);
        p.dirty = true;
    });
}

/// A shortcut can be pressed with the mouse anywhere, so the flyout opens where the tray is, on that screen.
fn tray_corner() -> POINT {
    unsafe {
        let mut at = mouse();
        let mut about = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), &mut about).as_bool() {
            at = POINT { x: about.rcMonitor.right - 1, y: about.rcMonitor.bottom - 1 };
        }
        at
    }
}

fn toggle(window: HWND, at: Option<POINT>) {
    let point = at.unwrap_or_else(mouse);
    let opened = with(|p| {
        if p.open && !p.peek {
            p.hide();
            return false;
        }
        // The click on the tray that closed the flyout must not open it again, also when the button was held for a while.
        let same = p.pressed.take().is_some_and(|at| (at.x - point.x).abs().max((at.y - point.y).abs()) < 40);
        let since = p.closed.elapsed();
        if since < Duration::from_millis(300) || same && since < Duration::from_secs(3) {
            return false;
        }
        p.show(point, false);
        true
    });
    if opened == Some(true) {
        // Outside `with`, because Windows calls the window back during this.
        let active = unsafe {
            let _ = SetForegroundWindow(window);
            let _ = SetFocus(Some(window));
            GetForegroundWindow() == window
        };
        with(|p| p.active = active);
    }
}

extern "system" fn on_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let low = (l.0 & 0xFFFF) as u32;
    match message {
        WM_TRAY | WM_TOGGLE | WM_HOTKEY | WM_INSTALL if LEAVING.load(Relaxed) => {}
        WM_INSTALL => install_here(),
        WM_SNAP => {
            with(|p| {
                p.icon();
                p.show_step();
                if p.open {
                    let snap = p.shared.snap.lock().unwrap().clone();
                    p.view.update(snap);
                    p.dirty = true;
                }
            });
        }
        WM_TOGGLE => toggle(window, None),
        WM_NEWS => {
            update::news().into_iter().for_each(hear);
            with(|p| {
                p.icon();
                p.view.step = update::step();
                p.dirty |= p.open;
            });
        }
        WM_TRAY => match tray::heard(w.0, l.0) {
            Some(Heard::Message) => match with(|p| std::mem::replace(&mut p.click, Click::Nothing)) {
                Some(Click::Update) => update_here(window),
                Some(Click::News) => open_page(window, Page::News),
                _ => {}
            },
            // Windows can tell about Enter twice, and the second would close the flyout again.
            Some(Heard::Open(_)) if low == tray::NIN_KEYSELECT && with(Program::told_twice) == Some(true) => {}
            Some(Heard::Open(at)) => toggle(window, at.map(|(x, y)| POINT { x, y })),
            Some(Heard::Menu(at)) => {
                with(|p| p.hide());
                let picked = tray::menu(window, at);
                if LEAVING.load(Relaxed) {
                    leave();
                    return LRESULT(0);
                }
                match picked {
                    tray::Pick::Open => toggle(window, None),
                    tray::Pick::Mixer => open_settings(w!("ms-settings:apps-volume")),
                    tray::Pick::Sound => open_settings(w!("ms-settings:sound")),
                    tray::Pick::Settings => open_page(window, Page::Settings),
                    tray::Pick::Install => install_here(),
                    tray::Pick::Look => {
                        open_page(window, Page::News);
                        with(|p| p.view.search = Search::Looking);
                        update::look_now(teller(window));
                    }
                    tray::Pick::Update => update_here(window),
                    tray::Pick::New => open_page(window, Page::News),
                    tray::Pick::Quit => leave(),
                    tray::Pick::None => {}
                }
            }
            Some(Heard::Mute) => {
                with(Program::mute_everything);
            }
            _ => {}
        },
        WM_HOTKEY if w.0 == 1 => toggle(window, Some(tray_corner())),
        WM_HOTKEY => {
            if let Some(which) = SHORTCUTS.into_iter().find(|which| *which as usize + 1 == w.0) {
                with(|p| p.pressed_keys(which));
            }
        }
        // A click on the small window with the volume leaves the keyboard where it is.
        WM_MOUSEACTIVATE if with(|p| p.peek) == Some(true) => return LRESULT(MA_NOACTIVATE as isize),
        WM_ACTIVATE if w.0 & 0xFFFF == 0 => {
            with(|p| p.hide());
        }
        WM_MOUSEMOVE => {
            with(|p| {
                let (x, y) = p.point(l);
                let actions = p.view.moved(x, y);
                p.act(actions);
            });
            unsafe {
                let mut leave = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: window,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut leave);
            }
        }
        WM_MOUSELEAVE => {
            with(|p| {
                p.view.left();
                p.dirty = true;
            });
        }
        WM_LBUTTONDOWN => {
            let outside = with(|p| {
                let at = p.point(l);
                if !p.inside(at) {
                    p.hide();
                    p.shown = Spring::at(0.);
                    return true;
                }
                let actions = p.view.down(at.0, at.1);
                p.act(actions);
                false
            });
            unsafe {
                if outside == Some(true) {
                    // The clear part around the flyout: pass the click on to what is under it.
                    let _ = ShowWindow(window, SW_HIDE);
                    press();
                } else {
                    SetCapture(window);
                }
            }
        }
        WM_LBUTTONUP => {
            with(|p| {
                p.view.up();
                p.dirty = true;
            });
            unsafe {
                let _ = ReleaseCapture();
            }
        }
        WM_MOUSEWHEEL => {
            with(|p| {
                let actions = p.view.wheel((w.0 >> 16 & 0xFFFF) as i16 as f32 / 120.);
                p.act(actions);
            });
        }
        WM_KEYDOWN | WM_SYSKEYDOWN if with(|p| p.listen(w.0 as u16)) == Some(true) => {}
        WM_KEYDOWN => {
            let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
            let key = match VIRTUAL_KEY(w.0 as u16) {
                VK_TAB if shift => Key::Back,
                VK_TAB | VK_DOWN => Key::Next,
                VK_UP => Key::Back,
                VK_LEFT => Key::Less,
                VK_RIGHT => Key::More,
                VK_M => Key::Mute,
                VK_O => Key::Route,
                VK_RETURN | VK_SPACE => Key::Press,
                VK_ESCAPE => Key::Escape,
                _ => return LRESULT(0),
            };
            with(|p| {
                let actions = p.view.key(key);
                p.act(actions);
            });
        }
        WM_SETCURSOR if low == HTCLIENT => {
            let hand = with(|p| p.view.points_at_button()).unwrap_or(false);
            unsafe {
                SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).ok());
            }
            return LRESULT(1);
        }
        WM_SETTINGCHANGE => {
            with(|p| {
                p.tray.forget();
                p.icon();
            });
        }
        // The part of Windows that draws the screen was started again, such as after a crash of the graphics driver.
        WM_DWMCOMPOSITIONCHANGED => {
            with(|p| p.recover(Err(Error::empty())));
        }
        // Its place may be on a screen that is gone.
        WM_DISPLAYCHANGE => {
            with(|p| {
                p.hide();
                p.tray.forget();
                p.icon();
            });
        }
        WM_TIMER if w.0 == tray::AGAIN => {
            unsafe {
                let _ = KillTimer(Some(window), tray::AGAIN);
            }
            with(|p| p.icon());
        }
        WM_DESTROY => leave(),
        _ if message == tray::taskbar_restarted() => {
            with(|p| {
                p.tray.add_again();
                p.icon();
            });
        }
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}
