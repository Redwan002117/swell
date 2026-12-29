#![windows_subsystem = "windows"]
//! Swell: a small volume mixer for the Windows tray.

mod apps;
mod audio;
mod draw;
mod install;
mod memory;
mod tray;
mod ui;
mod update;

use audio::{Cmd, Shared};
use draw::{Gfx, MARGIN};
use std::cell::RefCell;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use ui::{Action, Key, Spring, View, WIDTH};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const CLASS: PCWSTR = w!("SwellFlyout");
const WM_SNAP: u32 = WM_APP + 1;
const WM_TOGGLE: u32 = WM_APP + 2;
const WM_TRAY: u32 = WM_APP + 3;
const WM_NEWS: u32 = WM_APP + 4;

struct Program {
    window: HWND,
    gfx: Gfx,
    view: View,
    sound: Sender<Cmd>,
    shared: Shared,
    tray: tray::Tray,
    /// 0 is hidden and 1 is open.
    shown: Spring,
    open: bool,
    closed: Instant,
    last: Instant,
    /// When it last made sure that nothing covers it.
    raised: Instant,
    dirty: bool,
    scale: f32,
    size: (i32, i32),
    /// Windows let us take the keyboard, so it will also tell us when we lose it.
    active: bool,
    /// The last message next to the icon offered an update, so a click on it means yes.
    offering: bool,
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
        let gfx = Gfx::new(window, (100, 100), 1., None)?;
        let tray = tray::Tray::new(window, WM_TRAY);
        PROGRAM.set(Some(Program {
            window,
            gfx,
            view: View::new(ui::theme(false, None, glass)),
            sound,
            shared,
            tray,
            shown: Spring::at(0.),
            open: false,
            closed: Instant::now() - Duration::from_secs(1),
            last: Instant::now(),
            raised: Instant::now(),
            dirty: false,
            scale: 1.,
            size: (100, 100),
            active: false,
            offering: false,
        }));
        with(|p| {
            p.icon();
            let news = update::begin();
            install::refresh();
            let first = tray::first_start();
            if args.first().is_some_and(|a| a == "--installed") {
                p.tray.say("Swell is installed", "It starts with Windows. You can delete the file you downloaded.");
            } else if first {
                p.tray.say("Swell is here", "It starts with Windows. Right-click its icon to change that.");
            } else if let Some((title, text)) = news {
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
    /// Opens over the point that was clicked, on that screen.
    fn show(&mut self, at: POINT) {
        unsafe {
            let monitor = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
            let mut about = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(monitor, &mut about);
            let (mut dpi, mut same) = (96, 96);
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
            self.scale = dpi as f32 / 96.;
            let list = |r: RECT| [r.left, r.top, r.right, r.bottom];
            let free = (about.rcWork.bottom - about.rcWork.top) as f32 / self.scale;
            self.view.max_height = (free - 90.).min(680.);
            let scale = self.scale;
            let px = |v: f32| (v * scale).round() as i32;
            let size = (px(WIDTH + MARGIN * 2.), px(self.view.max_height + MARGIN * 2.));
            let (x, y) =
                ui::place(at.x, (px(WIDTH), px(self.view.max_height)), list(about.rcMonitor), list(about.rcWork), self.scale);

            self.view.theme = ui::theme(tray::light_apps(), tray::accent(), glass() && tray::see_through());
            let mut motion = BOOL(1);
            let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut motion as *mut _ as _), Default::default());
            self.view.motion = motion.as_bool();
            let snap = self.shared.snap.lock().unwrap().clone();
            self.view.open(snap);
            let _ = self.sound.send(Cmd::Show);

            self.size = size;
            let fitted = self.gfx.fit((size.0 as u32, size.1 as u32), self.scale);
            self.recover(fitted);
            self.open = true;
            self.shown = Spring::at(0.001);
            self.shown.to = 1.;
            self.last = Instant::now() - Duration::from_millis(16);
            self.dirty = true;
            self.frame();
            let (left, top) = (x - px(MARGIN), y - px(MARGIN));
            let _ = SetWindowPos(self.window, Some(HWND_TOPMOST), left, top, size.0, size.1, SWP_SHOWWINDOW);
        }
    }

    fn hide(&mut self) {
        if self.open {
            self.open = false;
            self.closed = Instant::now();
            self.shown.to = 0.;
            self.view.up();
            let _ = self.sound.send(Cmd::Hide);
        }
    }

    /// Where the flyout is inside the window. It grows upwards.
    fn panel(&self) -> ui::Rect {
        let h = self.view.height();
        ui::rect(MARGIN, self.size.1 as f32 / self.scale - MARGIN - h, WIDTH, h)
    }

    /// Draws when something changed. False when there was nothing to do.
    fn frame(&mut self) -> bool {
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        if !self.active && self.open && self.clicked_outside() {
            self.hide();
        }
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
        let painted = self.gfx.paint(panel, &theme, |g| moving = view.frame(dt, &peaks, g));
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
        let queue = self.gfx.take_queue();
        let size = (self.size.0 as u32, self.size.1 as u32);
        if let Ok(gfx) = Gfx::new(self.window, size, self.scale, queue) {
            self.gfx = gfx;
            let _ = self.gfx.pose(self.shown.x);
            self.dirty = true;
        }
    }

    fn clicked_outside(&self) -> bool {
        unsafe {
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 && WindowFromPoint(at) != self.window && self.shown.x > 0.5
        }
    }

    fn icon(&mut self) {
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
        self.tray.set(&self.gfx, heard.then_some(snap.master.volume), &text);
    }

    fn act(&mut self, actions: Vec<Action>) {
        for action in actions {
            match action {
                Action::Sound(cmd) => {
                    let _ = self.sound.send(cmd);
                }
                Action::Settings => {
                    self.hide();
                    open_settings(w!("ms-settings:sound"));
                }
                Action::Close => self.hide(),
            }
        }
        self.dirty = true;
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

/// Tells the window from another thread that there is news about updates.
fn teller(window: HWND) -> impl Fn() + Send + 'static {
    let handle = window.0 as usize;
    move || unsafe {
        let _ = PostMessageW(Some(HWND(handle as _)), WM_NEWS, WPARAM(0), LPARAM(0));
    }
}

fn hear(news: update::News) {
    use update::News::*;
    let offering = matches!(news, Here(_));
    let (title, text) = match news {
        Here(version) => (format!("Swell {version} is here"), "Click here to update. It takes a few seconds.".into()),
        Newest => ("Swell is up to date".into(), format!("{} is the newest version.", update::Version::own())),
        Silence => ("No answer about updates".into(), "GitHub can't be reached. Try again later.".into()),
        Installed => return unsafe { PostQuitMessage(0) },
        Failed(why) => ("The update did not work".into(), format!("{why} You still have the version from before.")),
    };
    with(|p| {
        p.offering = offering;
        p.tray.say(&title, &text);
    });
}

fn open_settings(what: PCWSTR) {
    unsafe {
        ShellExecuteW(None, w!("open"), what, None, None, SW_SHOWNORMAL);
    }
}

fn toggle(window: HWND, at: Option<POINT>) {
    let mut point = at.unwrap_or_default();
    if at.is_none() {
        unsafe {
            let _ = GetCursorPos(&mut point);
        }
    }
    let opened = with(|p| {
        if p.open {
            p.hide();
            return false;
        }
        // The click on the tray that closed the flyout must not open it again.
        if p.closed.elapsed() < Duration::from_millis(300) {
            return false;
        }
        p.show(point);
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
        WM_SNAP => {
            with(|p| {
                p.icon();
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
            with(|p| p.icon());
        }
        WM_TRAY => match low {
            tray::NIN_BALLOONUSERCLICK if with(|p| std::mem::take(&mut p.offering)) == Some(true) => {
                update::install(teller(window));
            }
            tray::NIN_SELECT | tray::NIN_KEYSELECT => {
                let at = POINT { x: (w.0 & 0xFFFF) as i16 as i32, y: (w.0 >> 16 & 0xFFFF) as i16 as i32 };
                toggle(window, (at.x != 0 || at.y != 0).then_some(at));
            }
            WM_CONTEXTMENU => {
                with(|p| p.hide());
                match tray::menu(window) {
                    tray::Pick::Open => toggle(window, None),
                    tray::Pick::Mixer => open_settings(w!("ms-settings:apps-volume")),
                    tray::Pick::Sound => open_settings(w!("ms-settings:sound")),
                    tray::Pick::Remember(on) => {
                        with(|p| p.sound.send(Cmd::Remember(on)));
                    }
                    tray::Pick::Install => {
                        if install::from_menu() {
                            unsafe { PostQuitMessage(0) }
                        }
                    }
                    tray::Pick::Look => update::look_now(teller(window)),
                    tray::Pick::Update => update::install(teller(window)),
                    tray::Pick::New(version) => open_settings(PCWSTR(HSTRING::from(update::page(version)).as_ptr())),
                    tray::Pick::Quit => unsafe { PostQuitMessage(0) },
                    tray::Pick::None => {}
                }
            }
            WM_MBUTTONUP => {
                with(|p| {
                    let muted = p.shared.snap.lock().unwrap().master.muted;
                    p.act(vec![Action::Sound(Cmd::MuteMaster(!muted))]);
                });
            }
            _ => {}
        },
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
                    mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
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
        WM_DESTROY => unsafe { PostQuitMessage(0) },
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
