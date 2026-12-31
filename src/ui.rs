//! The flyout itself: what is on it, where, how it moves and what a click does.
//! Nothing here talks to Windows, so it can be tested on its own.

mod page;

use crate::audio::{App, Cmd, Kind, Level, Peaks, Snap};
use crate::notes::{Line, Release};
use crate::settings::{Accent, Change, Look, SHORTCUTS, Settings, Size, Which};
use crate::update::Step;
pub use page::{Link, Search, Switch};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

pub const WIDTH: f32 = 364.;
pub const RADIUS: f32 = 24.;
const PAD: f32 = 14.;
const GAP: f32 = 8.;
const TILE: f32 = 60.;
const MASTER: f32 = 42.;
const APP: f32 = 44.;
/// How high the small window is that shows the new volume after a shortcut.
pub const PEEK: f32 = PAD * 2. + APP;
const ICON_ZONE: f32 = 44.;
/// The colour in the dark theme when nobody chose another.
const SWELL: u32 = 0x7FA6FB;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn inset(&self, by: f32) -> Rect {
        rect(self.x + by, self.y + by, self.w - by * 2., self.h - by * 2.)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub f32, pub f32, pub f32, pub f32);

impl Color {
    pub const fn hex(rgb: u32, a: f32) -> Self {
        Self((rgb >> 16 & 255) as f32 / 255., (rgb >> 8 & 255) as f32 / 255., (rgb & 255) as f32 / 255., a)
    }
    pub fn fade(self, by: f32) -> Self {
        Self(self.0, self.1, self.2, self.3 * by)
    }
    fn mix(self, to: Self, t: f32) -> Self {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Self(m(self.0, to.0), m(self.1, to.1), m(self.2, to.2), m(self.3, to.3))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Font {
    Title,
    Body,
    Small,
    Glyph,
    GlyphSmall,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// What the drawing part must be able to do.
pub trait Painter {
    /// How much can be seen of everything drawn from here on, from 0 to 1.
    fn veil(&mut self, seen: f32);
    fn fill(&mut self, r: Rect, radius: f32, color: Color);
    fn stroke(&mut self, r: Rect, radius: f32, width: f32, color: Color);
    fn text(&mut self, text: &str, font: Font, align: Align, r: Rect, color: Color);
    /// Text over as many lines as it needs, the first letters of it bold.
    fn words(&mut self, text: &str, bold: u32, r: Rect, color: Color);
    /// How high that is when it is this wide.
    fn tall(&mut self, text: &str, bold: u32, width: f32) -> f32;
    fn icon(&mut self, app: &App, r: Rect, alpha: f32);
    /// Everything until `unclip` stays inside this rounded shape.
    fn clip(&mut self, r: Rect, radius: f32);
    fn unclip(&mut self);
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub glass: Color,
    pub edge: Color,
    text: Color,
    quiet: Color,
    tile: Color,
    hover: Color,
    accent: Color,
    ink: Color,
}

/// `glass`: Windows shows what is behind the panel, blurred. Without it the panel is solid.
pub fn theme(light: bool, accent: Option<u32>, glass: bool) -> Theme {
    let accent_of = |usual: u32| Color::hex(accent.unwrap_or(usual), 1.);
    let mut t = if light {
        Theme {
            glass: Color::hex(0xF3F5F9, 0.86),
            edge: Color::hex(0x000000, 0.10),
            text: Color::hex(0x14171F, 1.),
            quiet: Color::hex(0x14171F, 0.64),
            tile: Color::hex(0x10182C, 0.06),
            hover: Color::hex(0x10182C, 0.06),
            accent: accent_of(0x6E9BF8),
            ink: Color::hex(0x0B1220, 1.),
        }
    } else {
        Theme {
            glass: Color::hex(0x121316, 0.66),
            edge: Color::hex(0xFFFFFF, 0.12),
            text: Color::hex(0xFFFFFF, 0.96),
            quiet: Color::hex(0xFFFFFF, 0.66),
            tile: Color::hex(0xFFFFFF, 0.075),
            hover: Color::hex(0xFFFFFF, 0.06),
            accent: accent_of(SWELL),
            ink: Color::hex(0x0B1220, 1.),
        }
    };
    if !glass {
        t.glass.3 = 1.;
    }
    let bright = 0.299 * t.accent.0 + 0.587 * t.accent.1 + 0.114 * t.accent.2;
    if bright < 0.45 {
        t.ink = Color::hex(0xFFFFFF, 1.);
    }
    t
}

/// A value that glides to where it should be and never overshoots.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub x: f32,
    v: f32,
    pub to: f32,
}

impl Spring {
    pub fn at(x: f32) -> Self {
        Self { x, v: 0., to: x }
    }
    /// The exact answer for any step, so 60 and 144 pictures a second move the same way.
    pub fn step(&mut self, dt: f32, speed: f32) {
        let d = self.x - self.to;
        let t = (self.v + speed * d) * dt;
        let e = (-speed * dt).exp();
        self.v = (self.v - speed * t) * e;
        self.x = self.to + (d + t) * e;
        if (self.x - self.to).abs() < 0.0005 && self.v.abs() < 0.005 {
            (self.x, self.v) = (self.to, 0.);
        }
    }
    pub fn moving(&self) -> bool {
        self.x != self.to || self.v != 0.
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Hit {
    Output,
    Mic,
    Master,
    MasterIcon,
    Device(String),
    App(String),
    AppIcon(String),
    AppMore(String),
    /// Which app, and which output: none is "same as everything else".
    Chip(String, Option<String>),
    Settings,
    Scroll,
    // From here on they are on the settings page.
    Back,
    Switch(Switch),
    Look(Look),
    Size(Size),
    Colour(Accent),
    Keys(Which),
    NoKeys(Which),
    /// An app and its name.
    Known(String, String),
    Link(Link),
    /// A version on the page with the changes. A click does nothing, but Tab stops there.
    Release(usize),
}

impl Hit {
    /// The part that carries the hover light.
    fn base(&self) -> Hit {
        match self {
            Hit::MasterIcon => Hit::Master,
            Hit::AppIcon(k) | Hit::AppMore(k) => Hit::App(k.clone()),
            other => other.clone(),
        }
    }
}

pub enum Action {
    Sound(Cmd),
    Change(Change),
    Link(Link),
    Close,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    /// Only the main volume, for a moment after a shortcut.
    Peek,
    Mixer,
    Settings,
    News,
}

#[derive(Clone, PartialEq, Debug)]
enum Part {
    Output,
    Mic,
    Device(usize),
    Master,
    Heading,
    App(String),
    Chips(String),
    Empty,
    Back,
    Title(&'static str),
    Switch(Switch),
    Looks,
    Sizes,
    Colours,
    Keys(Which),
    Known(String, String),
    Link(Link),
    Search,
    Release(usize),
    /// Which version, and which of its lines.
    Line(usize, usize),
}

#[derive(Clone, Debug)]
struct Item {
    part: Part,
    r: Rect,
    /// Inside the list that scrolls.
    scrolls: bool,
}

/// How a part gets into the picture.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// It simply is there, because the whole page comes in.
    There,
    /// From below, with the flyout that opens.
    Up,
    /// Between the others, later.
    In,
    /// It fades out.
    Out,
}

pub struct View {
    pub snap: Snap,
    pub theme: Theme,
    /// Off when Windows is told not to animate.
    pub motion: bool,
    pub max_height: f32,
    pub settings: Settings,
    /// A newer version that can be installed.
    pub offer: Option<String>,
    pub search: Search,
    /// How far the update is that runs now.
    pub step: Option<Step>,
    /// Where the light is that runs along the bar while nobody knows how long it takes.
    light: f32,
    releases: Vec<Release>,
    /// How high each line about a version is, measured when it is first needed.
    tall: HashMap<(usize, usize), f32>,
    /// The shortcut that gets the next keys.
    pub listening: Option<Which>,
    /// The last keys could not be a shortcut.
    pub wrong_keys: bool,
    /// Shortcuts that belong to another program.
    pub taken: [bool; SHORTCUTS.len()],
    page: Page,
    /// Whose volume the small window shows. None is the main one.
    pub front: Option<String>,
    order: Vec<String>,
    devices_open: bool,
    route_open: Option<String>,
    drag: Option<Hit>,
    pointer: Option<(f32, f32)>,
    focus: Option<Hit>,
    /// What the user just set, until Windows reports it back.
    held: HashMap<Hit, (Level, Instant)>,
    anim: HashMap<String, Spring>,
    used: HashSet<String>,
    peaks: HashMap<String, f32>,
    hits: Vec<(Rect, Hit)>,
    height: Spring,
    scroll: Spring,
    /// How far a page has come in, and from which side. 0 is no side: the flyout itself opens.
    enter: Spring,
    side: f32,
    /// What was there in the last picture, and what still fades out.
    past: Vec<Item>,
    gone: Vec<Item>,
    overflow: f32,
}

impl View {
    pub fn new(theme: Theme) -> Self {
        Self {
            snap: Snap::default(),
            theme,
            motion: true,
            max_height: 700.,
            settings: Settings::default(),
            offer: None,
            search: Search::Rest,
            step: None,
            light: 0.,
            releases: vec![],
            tall: HashMap::new(),
            listening: None,
            wrong_keys: false,
            taken: Default::default(),
            page: Page::Mixer,
            front: None,
            order: vec![],
            devices_open: false,
            route_open: None,
            drag: None,
            pointer: None,
            focus: None,
            held: HashMap::new(),
            anim: HashMap::new(),
            used: HashSet::new(),
            peaks: HashMap::new(),
            hits: vec![],
            height: Spring::at(0.),
            scroll: Spring::at(0.),
            enter: Spring::at(1.),
            side: 0.,
            past: vec![],
            gone: vec![],
            overflow: 0.,
        }
    }

    /// Fresh each time it opens: nothing expanded, apps that play on top.
    pub fn open(&mut self, snap: Snap, page: Page) {
        self.page = page;
        (self.enter, self.side) = (Spring::at(1.), 0.);
        self.past.clear();
        self.gone.clear();
        self.search = Search::Rest;
        self.listening = None;
        self.order.clear();
        self.devices_open = false;
        self.route_open = None;
        self.drag = None;
        self.pointer = None;
        self.focus = None;
        self.held.clear();
        self.anim.clear();
        self.peaks.clear();
        self.scroll = Spring::at(0.);
        self.update(snap);
        self.height = Spring::at(self.layout().1);
    }

    pub fn update(&mut self, snap: Snap) {
        self.snap = snap;
        let first = self.order.is_empty();
        let hidden = &self.settings.hidden;
        self.order.retain(|key| !hidden.contains_key(key) && self.snap.apps.iter().any(|a| &a.key == key));
        let fresh = |a: &&App| !self.order.contains(&a.key) && !hidden.contains_key(&a.key);
        let mut new: Vec<&App> = self.snap.apps.iter().filter(fresh).collect();
        new.sort_by_key(|a| (a.system, first && !a.playing, a.name.to_lowercase()));
        let new: Vec<String> = new.iter().map(|a| a.key.clone()).collect();
        // Rows never swap places while the flyout is open; new ones join above the system sounds.
        let at = self.order.iter().position(|k| k == crate::apps::SYSTEM).unwrap_or(self.order.len());
        self.order.splice(at..at, new);
        if self.route_open.as_ref().is_some_and(|k| !self.order.contains(k)) {
            self.route_open = None;
        }
    }

    pub fn page(&self) -> Page {
        self.page
    }

    pub fn height(&self) -> f32 {
        self.height.x
    }

    fn app(&self, key: &str) -> Option<&App> {
        self.snap.apps.iter().find(|a| a.key == key)
    }

    fn level(&self, what: &Hit) -> Level {
        if let Some((level, _)) = self.held.get(what) {
            return *level;
        }
        match what {
            Hit::Master => self.snap.master,
            Hit::Mic => self.snap.mic.as_ref().map(|m| m.1).unwrap_or_default(),
            Hit::App(key) => self.app(key).map(|a| a.level).unwrap_or_default(),
            _ => Level::default(),
        }
    }

    /// Where everything goes, and the height of the whole flyout.
    fn layout(&self) -> (Vec<Item>, f32, f32) {
        match self.page {
            Page::Mixer => {}
            Page::Peek => {
                let app = self.front.clone().filter(|key| self.app(key).is_some());
                let (part, h) = app.map_or((Part::Master, MASTER), |key| (Part::App(key), APP));
                let r = rect(PAD, PAD, WIDTH - PAD * 2., h);
                return (vec![Item { part, r, scrolls: false }], h + PAD * 2., 0.);
            }
            Page::Settings => return self.settings_layout(),
            Page::News => return self.news_layout(),
        }
        let mut items = vec![];
        let inner = WIDTH - PAD * 2.;
        let mut y = PAD;
        let mut add = |part, r, scrolls| items.push(Item { part, r, scrolls });
        if self.snap.mic.is_some() {
            let half = (inner - GAP) / 2.;
            add(Part::Output, rect(PAD, y, half, TILE), false);
            add(Part::Mic, rect(PAD + half + GAP, y, half, TILE), false);
        } else {
            add(Part::Output, rect(PAD, y, inner, TILE), false);
        }
        y += TILE + GAP;
        if self.devices_open {
            for i in 0..self.snap.outputs.len() {
                add(Part::Device(i), rect(PAD, y, inner, 40.), false);
                y += 42.;
            }
            y += GAP - 2.;
        }
        add(Part::Master, rect(PAD, y, inner, MASTER), false);
        y += MASTER + 10.;
        add(Part::Heading, rect(PAD, y, inner, 28.), false);
        y += 32.;
        let top = y;
        if self.order.is_empty() {
            add(Part::Empty, rect(PAD, y, inner, 52.), false);
            y += 52. + GAP;
        }
        for key in &self.order {
            add(Part::App(key.clone()), rect(PAD, y, inner, APP), true);
            y += APP;
            if self.route_open.as_ref() == Some(key) {
                let rows = (self.snap.outputs.len() + 1).div_ceil(3) as f32;
                add(Part::Chips(key.clone()), rect(PAD, y + 6., inner, rows * 36. - 6.), true);
                y += rows * 36. + 2.;
            }
            y += 6.;
        }
        let whole = y - 6. + PAD;
        let height = whole.min(self.max_height).max(top);
        (items, height, whole - height)
    }

    /// The start of the list that scrolls.
    fn list_top(items: &[Item]) -> f32 {
        items.iter().find(|i| i.scrolls).map(|i| i.r.y).unwrap_or(f32::MAX)
    }

    fn glide(&mut self, id: String, to: f32, from: f32, dt: f32, speed: f32) -> f32 {
        let motion = self.motion;
        let s = self.anim.entry(id.clone()).or_insert_with(|| Spring::at(from));
        s.to = to;
        if motion {
            s.step(dt, speed)
        } else {
            *s = Spring::at(to)
        }
        let x = s.x;
        self.used.insert(id);
        x
    }

    /// Moves everything one step and draws it. True while something still moves.
    pub fn frame(&mut self, dt: f32, peaks: &Peaks, p: &mut dyn Painter) -> bool {
        let now = Instant::now();
        let dragged = self.drag.clone();
        self.held.retain(|what, (_, at)| dragged.as_ref() == Some(what) || now - *at < Duration::from_millis(350));

        self.measure(p);
        let (mut items, height, overflow) = self.layout();
        self.leave(&items);
        self.overflow = overflow.max(0.);
        self.height.to = height;
        self.scroll.to = self.scroll.to.clamp(0., self.overflow);
        if self.motion {
            self.height.step(dt, 26.);
            self.scroll.step(dt, 24.);
            self.enter.step(dt, 20.);
        } else {
            self.height = Spring::at(height);
            self.scroll = Spring::at(self.scroll.to);
            self.enter = Spring::at(1.);
        }
        let aside = self.side * (1. - self.enter.x) * 36.;
        items.iter_mut().for_each(|i| i.r.x += aside);
        let first = self.anim.is_empty();
        self.used.clear();
        self.hits.clear();
        let list_top = Self::list_top(&items);
        let panel = rect(0., 0., WIDTH, self.height.x);
        p.clip(panel, 0.);
        p.veil(self.enter.x);

        let gone = std::mem::take(&mut self.gone);
        for item in gone.iter().filter(|i| !i.scrolls) {
            self.draw(item, 0., dt, peaks, p, panel, Way::Out);
        }
        for item in items.iter().filter(|i| !i.scrolls) {
            self.draw(item, 0., dt, peaks, p, panel, if first { Way::There } else { Way::In });
        }
        if list_top < f32::MAX {
            let list = rect(0., list_top - 4., WIDTH, (self.height.x - list_top + 4.).max(0.));
            p.clip(list, 0.);
            if self.overflow > 0. {
                self.hits.push((list, Hit::Scroll));
            }
            for item in gone.iter().filter(|i| i.scrolls) {
                self.draw(item, self.scroll.x, dt, peaks, p, list, Way::Out);
            }
            let way = match first {
                true if self.side == 0. => Way::Up,
                true => Way::There,
                false => Way::In,
            };
            for item in items.iter().filter(|i| i.scrolls) {
                self.draw(item, self.scroll.x, dt, peaks, p, list, way);
            }
            p.unclip();
            if self.overflow > 0. {
                let part = list.h / (list.h + self.overflow);
                let size = (list.h - 20.) * part;
                let at = list.y + 6. + (list.h - 20. - size) * (self.scroll.x / self.overflow);
                p.fill(rect(WIDTH - 7., at, 3., size), 1.5, self.theme.quiet.fade(0.4));
            }
        }
        p.veil(1.);
        p.unclip();
        self.gone = gone;
        self.past = items;
        let used = std::mem::take(&mut self.used);
        self.anim.retain(|id, _| used.contains(id));
        // The seconds go on even when nothing else moves.
        let updating = self.page == Page::News && self.search == Search::Installing;
        updating
            || self.height.moving()
            || self.scroll.moving()
            || self.enter.moving()
            || self.anim.values().any(Spring::moving)
            || !self.held.is_empty()
    }

    /// What is no longer in the layout fades out where it was, instead of being gone at once.
    fn leave(&mut self, items: &[Item]) {
        let past = std::mem::take(&mut self.past);
        if self.page != Page::Mixer {
            return;
        }
        self.gone.extend(past);
        let anim = &self.anim;
        self.gone.retain(|old| {
            let seen = anim.get(&format!("a {:?}", old.part)).is_some_and(|a| a.x > 0.02);
            seen && !items.iter().any(|i| i.part == old.part)
        });
    }

    fn hover(&mut self, what: &Hit, dt: f32) -> f32 {
        let on = match &self.drag {
            Some(drag) => drag == what,
            None => self.pointed().is_some_and(|h| &h.base() == what),
        };
        self.glide(format!("hover {what:?}"), on as u8 as f32, 0., dt, 30.)
    }

    fn pointed(&self) -> Option<Hit> {
        let (x, y) = self.pointer?;
        self.hit(x, y)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(&mut self, item: &Item, scroll: f32, dt: f32, peaks: &Peaks, p: &mut dyn Painter, within: Rect, way: Way) {
        let buttons = self.hits.len();
        self.draw_part(item, scroll, dt, peaks, p, within, way);
        if way == Way::Out {
            // It can still be seen, but no longer be clicked.
            self.hits.truncate(buttons);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_part(&mut self, item: &Item, scroll: f32, dt: f32, peaks: &Peaks, p: &mut dyn Painter, within: Rect, way: Way) {
        let t = self.theme;
        let id = format!("{:?}", item.part);
        let (from, seen) = match way {
            Way::There => (0., 1.),
            Way::Up => (16., 0.),
            Way::In | Way::Out => (-10., 0.),
        };
        // While they come in, the lower ones take a little longer, so the list rolls out.
        let coming = way != Way::Out && item.scrolls && self.anim.get(&format!("a {id}")).is_none_or(|a| a.x < 1.);
        let lag = if coming { (item.r.y / 60.).min(9.) } else { 0. };
        let (to, end) = if way == Way::Out { (item.r.y - 8., 0.) } else { (item.r.y, 1.) };
        let y = self.glide(format!("y {id}"), to, item.r.y + from, dt, 26. - lag);
        let a = self.glide(format!("a {id}"), end, seen, dt, if way == Way::Out { 34. } else { 22. - lag });
        let r = Rect { y: y - scroll, ..item.r };
        if r.y > within.y + within.h || r.y + r.h < within.y {
            return;
        }
        match &item.part {
            Part::Output => {
                let hover = self.hover(&Hit::Output, dt);
                let (name, kind) = match &self.snap.output {
                    Some(d) => (d.name.clone(), d.kind),
                    None => ("No output".into(), Kind::Speakers),
                };
                let on = self.snap.output.is_some();
                let on = self.glide("on output".into(), on as u8 as f32, 1., dt, 24.);
                self.tile(p, r, on, hover, device_glyph(kind), &name, "Output", a);
                let turn = if self.devices_open { "\u{E70E}" } else { "\u{E70D}" };
                p.text(turn, Font::GlyphSmall, Align::Center, rect(r.x + r.w - 30., r.y, 22., r.h), t.quiet.fade(a));
                self.hits.push((r, Hit::Output));
                self.ring(p, r, 18., &Hit::Output);
            }
            Part::Mic => {
                let hover = self.hover(&Hit::Mic, dt);
                let on = !self.level(&Hit::Mic).muted;
                let name = self.snap.mic.as_ref().map(|m| m.0.name.clone()).unwrap_or_default();
                let (glyph, state) = if on { ("\u{E720}", "Mic is on") } else { ("\u{F781}", "Mic is muted") };
                let on = self.glide("on mic".into(), on as u8 as f32, on as u8 as f32, dt, 24.);
                self.tile(p, r, on, hover, glyph, &name, state, a);
                self.hits.push((r, Hit::Mic));
                self.ring(p, r, 18., &Hit::Mic);
            }
            Part::Device(i) => {
                let Some(d) = self.snap.outputs.get(*i).cloned() else { return };
                let hit = Hit::Device(d.id.clone());
                let hover = self.hover(&hit, dt);
                let chosen = self.snap.output.as_ref().is_some_and(|o| o.id == d.id);
                let on = self.glide(format!("on {id}"), chosen as u8 as f32, 0., dt, 26.);
                p.fill(r, 13., t.accent.fade(0.20 * on * a));
                p.fill(r, 13., t.hover.fade(hover * a));
                let ink = t.quiet.mix(t.accent, on);
                p.text(device_glyph(d.kind), Font::Glyph, Align::Center, rect(r.x + 4., r.y, 36., r.h), ink.fade(a));
                p.text(&d.name, Font::Body, Align::Left, rect(r.x + 44., r.y, r.w - 84., r.h), t.text.fade(a));
                if on > 0.01 {
                    p.text(
                        "\u{E73E}",
                        Font::GlyphSmall,
                        Align::Center,
                        rect(r.x + r.w - 36., r.y, 28., r.h),
                        t.accent.fade(on * a),
                    );
                }
                self.hits.push((r, hit.clone()));
                self.ring(p, r, 13., &hit);
            }
            Part::Master => {
                let hit = Hit::Master;
                let hover = self.hover(&hit, dt);
                let level = self.level(&hit);
                let v = self.glide_level("master", level, &hit, dt);
                let peak = self.peak("master", if level.muted { 0. } else { peaks.master }, dt);
                let color = self.glide("on master".into(), !level.muted as u8 as f32, 1., dt, 24.);
                let fill = t.quiet.fade(0.55).mix(t.accent, color);
                p.fill(r, r.h / 2., t.tile);
                p.fill(r, r.h / 2., t.hover.fade(hover));
                bar(p, r, r.h / 2., v, fill);
                bar(p, r, r.h / 2., v * peak, Color::hex(0xFFFFFF, 0.24));
                // The words change colour exactly where the filled part ends.
                let split = r.x + r.w * v - if v < 0.99 { 5. } else { 0. };
                for (part, ink) in [
                    (rect(r.x, r.y, (split - r.x).max(0.), r.h), t.ink),
                    (rect(split.max(r.x), r.y, (r.x + r.w - split).max(0.), r.h), t.text),
                ] {
                    p.clip(part, 0.);
                    p.text(volume_glyph(level), Font::Glyph, Align::Center, rect(r.x + 4., r.y, 36., r.h), ink);
                    p.text(&percent(v), Font::Title, Align::Right, rect(r.x + 60., r.y, r.w - 76., r.h), ink);
                    p.unclip();
                }
                self.hits.push((r, hit.clone()));
                self.hits.push((Rect { w: ICON_ZONE, ..r }, Hit::MasterIcon));
                self.ring(p, r, r.h / 2., &hit);
            }
            Part::Heading => {
                p.text("Apps", Font::Small, Align::Left, rect(r.x + 4., r.y, 200., r.h), t.quiet);
                let hover = self.hover(&Hit::Settings, dt);
                let button = rect(r.x + r.w - 32., r.y - 2., 32., 32.);
                p.fill(button, 16., t.hover.fade(hover * 1.6));
                p.text("\u{E713}", Font::GlyphSmall, Align::Center, button, t.quiet.mix(t.text, hover));
                self.hits.push((button, Hit::Settings));
                self.ring(p, button, 16., &Hit::Settings);
            }
            Part::Empty => {
                let (what, then) = if self.snap.apps.is_empty() {
                    ("No app is playing sound", "Play something and it shows up here")
                } else {
                    ("All apps are hidden", "Show them again in the settings")
                };
                // Slowly, because right after the start the apps come a moment later.
                let a = a * self.glide("nobody".into(), 1., 0., dt, 5.);
                p.text(what, Font::Body, Align::Center, rect(r.x, r.y + 4., r.w, 22.), t.text.fade(a));
                p.text(then, Font::Small, Align::Center, rect(r.x, r.y + 25., r.w, 20.), t.quiet.fade(a));
            }
            Part::App(key) => {
                let Some(app) = self.app(key).cloned() else { return };
                self.app_row(&app, r, a, dt, peaks, p, within);
            }
            Part::Chips(key) => {
                let route = self.app(key).and_then(|a| a.route.clone());
                let mut choices = vec![(None, "Default".to_string())];
                choices.extend(self.snap.outputs.iter().map(|d| (Some(d.id.clone()), d.name.clone())));
                let w = (r.w - 12.) / 3.;
                for (i, (to, name)) in choices.into_iter().enumerate() {
                    let c = rect(r.x + (i % 3) as f32 * (w + 6.), r.y + (i / 3) as f32 * 36., w, 30.);
                    let hit = Hit::Chip(key.clone(), to.clone());
                    let hover = self.hover(&hit, dt);
                    let on = self.glide(format!("on {hit:?}"), (to == route) as u8 as f32, 0., dt, 26.);
                    p.fill(c, 15., t.tile.mix(t.accent, on).fade(a));
                    p.fill(c, 15., t.hover.fade(hover * a));
                    p.text(&name, Font::Small, Align::Center, c.inset(4.), t.text.mix(t.ink, on).fade(a));
                    self.push_within(c, hit.clone(), within);
                    self.ring(p, c, 15., &hit);
                }
            }
            part => self.draw_setting(part, r, a, dt, p, within),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn app_row(&mut self, app: &App, r: Rect, a: f32, dt: f32, peaks: &Peaks, p: &mut dyn Painter, within: Rect) {
        let t = self.theme;
        let hit = Hit::App(app.key.clone());
        let hover = self.hover(&hit, dt);
        let level = self.level(&hit);
        let v = self.glide_level(&app.key, level, &hit, dt);
        let heard = if level.muted { 0. } else { peaks.apps.get(&app.key).copied().unwrap_or(0.) };
        let peak = self.peak(&app.key, heard, dt);
        let on = self.glide(format!("on {}", app.key), !level.muted as u8 as f32, 1., dt, 24.);
        let radius = 15.;
        p.fill(r, radius, t.tile.fade(a));
        let color = t.quiet.fade(0.18).mix(t.accent.fade(0.30), on);
        bar(p, r, radius, v, color.fade(a));
        bar(p, r, radius, v * peak, t.accent.fade(0.34 * a));
        p.fill(r, radius, t.hover.fade(hover * a));

        let dim = a * (0.5 + 0.5 * on);
        let icon = rect(r.x + 10., r.y + 10., 24., 24.);
        if app.icon.is_some() {
            p.icon(app, icon, dim);
        } else {
            let glyph = if app.system { "\u{E7F5}" } else { "\u{E8D6}" };
            p.text(glyph, Font::Glyph, Align::Center, icon.inset(-4.), t.text.fade(dim));
        }
        // An app that plays somewhere else says where.
        let away = (!app.system && self.snap.output.as_ref().is_some_and(|o| o.id != app.device))
            .then(|| self.snap.outputs.iter().find(|d| d.id == app.device).map(|d| d.name.clone()))
            .flatten();
        let more = if app.system || self.snap.outputs.len() < 2 || self.page == Page::Peek { 0. } else { 26. };
        let name = rect(r.x + 44., r.y, r.w - 44. - 54. - more, r.h);
        match away {
            Some(place) => {
                p.text(&app.name, Font::Body, Align::Left, rect(name.x, r.y + 5., name.w, 19.), t.text.fade(dim));
                p.text(&format!("on {place}"), Font::Small, Align::Left, rect(name.x, r.y + 22., name.w, 16.), t.quiet.fade(dim));
            }
            None => p.text(&app.name, Font::Body, Align::Left, name, t.text.fade(dim)),
        }
        let number = rect(r.x + r.w - 58. - more, r.y, 46., r.h);
        if level.muted {
            p.text("\u{E74F}", Font::GlyphSmall, Align::Right, number, t.quiet.fade(a));
        } else {
            p.text(&percent(v), Font::Small, Align::Right, number, t.text.fade(0.85 * a));
        }
        self.push_within(r, hit.clone(), within);
        self.push_within(Rect { w: 40., ..r }, Hit::AppIcon(app.key.clone()), within);
        if more > 0. {
            let open = self.route_open.as_ref() == Some(&app.key);
            let button = rect(r.x + r.w - 34., r.y, 30., r.h);
            let glyph = if open { "\u{E70E}" } else { "\u{E70D}" };
            p.text(glyph, Font::GlyphSmall, Align::Center, button, t.quiet.fade(a * (0.55 + 0.45 * hover)));
            self.push_within(button, Hit::AppMore(app.key.clone()), within);
        }
        self.ring(p, r, radius, &hit);
    }

    /// A part that has scrolled out of the list can't be clicked.
    fn push_within(&mut self, r: Rect, hit: Hit, within: Rect) {
        let top = r.y.max(within.y);
        let end = (r.y + r.h).min(within.y + within.h);
        if end > top {
            self.hits.push((rect(r.x, top, r.w, end - top), hit));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tile(&self, p: &mut dyn Painter, r: Rect, on: f32, hover: f32, glyph: &str, name: &str, state: &str, a: f32) {
        let t = self.theme;
        p.fill(r, 18., t.tile.mix(t.accent.fade(0.20), on).fade(a));
        p.fill(r, 18., t.hover.fade(hover * a));
        let round = rect(r.x + 11., r.y + 12., 36., 36.);
        p.fill(round, 18., t.tile.fade(1.6).mix(t.accent, on).fade(a));
        p.text(glyph, Font::Glyph, Align::Center, round, t.text.mix(t.ink, on).fade(a));
        let words = rect(r.x + 57., r.y, r.w - 57. - 10., r.h);
        let short = if state == "Output" { 22. } else { 0. };
        p.text(name, Font::Title, Align::Left, rect(words.x, r.y + 12., words.w - short, 20.), t.text.fade(a));
        p.text(state, Font::Small, Align::Left, rect(words.x, r.y + 31., words.w - short, 17.), t.quiet.fade(a));
    }

    fn ring(&self, p: &mut dyn Painter, r: Rect, radius: f32, hit: &Hit) {
        if self.focus.as_ref() == Some(hit) {
            p.stroke(r.inset(1.), radius - 1., 2., self.theme.text);
        }
    }

    /// Follows the hand at once, and glides when something else moved the volume.
    fn glide_level(&mut self, id: &str, level: Level, hit: &Hit, dt: f32) -> f32 {
        let speed = if self.drag.as_ref() == Some(hit) { 70. } else { 28. };
        self.glide(format!("v {id}"), level.volume, level.volume, dt, speed)
    }

    /// Up fast, down slowly, as on a real meter.
    fn peak(&mut self, id: &str, heard: f32, dt: f32) -> f32 {
        let now = self.peaks.entry(id.to_string()).or_default();
        let time = if heard > *now { 0.03 } else { 0.16 };
        *now += (heard - *now) * (1. - (-dt / time).exp());
        *now
    }

    fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        self.hits.iter().rev().find(|(r, _)| r.has(x, y)).map(|(_, h)| h.clone())
    }

    /// Whether the hand should look like one that clicks.
    pub fn points_at_button(&self) -> bool {
        !matches!(self.pointed(), None | Some(Hit::Scroll))
    }

    pub fn moved(&mut self, x: f32, y: f32) -> Vec<Action> {
        self.pointer = Some((x, y));
        match self.drag.clone() {
            Some(hit) => self.slide(&hit, x),
            None => vec![],
        }
    }

    pub fn left(&mut self) {
        self.pointer = None;
    }

    pub fn down(&mut self, x: f32, y: f32) -> Vec<Action> {
        self.pointer = Some((x, y));
        self.focus = None;
        self.listening = None;
        match self.hit(x, y) {
            Some(hit @ (Hit::Master | Hit::App(_))) => {
                self.drag = Some(hit.clone());
                self.slide(&hit, x)
            }
            Some(hit) => self.press(&hit),
            None => vec![],
        }
    }

    pub fn up(&mut self) {
        self.drag = None;
    }

    fn slide(&mut self, hit: &Hit, x: f32) -> Vec<Action> {
        let left = PAD;
        let part = ((x - left) / (WIDTH - PAD * 2.)).clamp(0., 1.);
        self.set(hit, (part * 100.).round() / 100.)
    }

    fn set(&mut self, hit: &Hit, volume: f32) -> Vec<Action> {
        let before = self.level(hit);
        let volume = volume.clamp(0., 1.);
        let mut out = vec![];
        // Moving a muted slider means you want to hear it.
        if before.muted && volume > 0. {
            out.push(Action::Sound(mute(hit, false)));
        }
        if before.volume != volume {
            out.push(Action::Sound(match hit {
                Hit::App(key) => Cmd::App(key.clone(), volume),
                _ => Cmd::Master(volume),
            }));
        }
        let muted = before.muted && volume == 0.;
        self.held.insert(hit.clone(), (Level { volume, muted }, Instant::now()));
        out
    }

    /// One press of the shortcut for louder or quieter.
    pub fn nudge(&mut self, louder: bool) -> Vec<Action> {
        let level = self.level(&Hit::Master);
        let to = level.step(louder);
        if !to.muted {
            return self.set(&Hit::Master, to.volume);
        }
        self.held.insert(Hit::Master, (to, Instant::now()));
        vec![Action::Sound(Cmd::Master(to.volume))]
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    fn toggle(&mut self, hit: Hit) -> Vec<Action> {
        let mut level = self.level(&hit);
        level.muted = !level.muted;
        self.held.insert(hit.clone(), (level, Instant::now()));
        vec![Action::Sound(mute(&hit, level.muted))]
    }

    fn press(&mut self, hit: &Hit) -> Vec<Action> {
        match hit {
            Hit::Output => {
                self.devices_open = !self.devices_open && !self.snap.outputs.is_empty();
                vec![]
            }
            Hit::Mic => self.toggle(Hit::Mic),
            Hit::Master | Hit::MasterIcon => self.toggle(Hit::Master),
            Hit::App(key) | Hit::AppIcon(key) => self.toggle(Hit::App(key.clone())),
            Hit::AppMore(key) => {
                self.route_open = (self.route_open.as_ref() != Some(key)).then(|| key.clone());
                vec![]
            }
            Hit::Device(id) => {
                self.devices_open = false;
                if self.snap.output.as_ref().is_some_and(|o| &o.id == id) {
                    return vec![];
                }
                self.snap.output = self.snap.outputs.iter().find(|d| &d.id == id).cloned();
                vec![Action::Sound(Cmd::Default(id.clone()))]
            }
            Hit::Chip(key, to) => {
                if let Some(app) = self.snap.apps.iter_mut().find(|a| &a.key == key) {
                    if &app.route == to {
                        return vec![];
                    }
                    app.route = to.clone();
                }
                vec![Action::Sound(Cmd::Route(key.clone(), to.clone()))]
            }
            Hit::Settings => {
                self.turn_to(Page::Settings);
                vec![]
            }
            Hit::Scroll => vec![],
            hit => self.press_setting(hit),
        }
    }

    /// One notch of the wheel is 1. Over a slider it changes the volume, elsewhere it scrolls.
    pub fn wheel(&mut self, notches: f32) -> Vec<Action> {
        let Some(at) = self.pointed().map(|h| h.base()) else { return vec![] };
        // With a long list, the icons and names scroll and the right half changes the volume.
        let slider = match (&at, self.pointer) {
            (Hit::Master, _) => true,
            (Hit::App(_), Some((x, _))) => self.overflow <= 0. || x > WIDTH / 2.,
            _ => false,
        };
        if slider {
            let volume = self.level(&at).volume + notches * 0.02;
            return self.set(&at, volume);
        }
        self.scroll.to = (self.scroll.to - notches * 56.).clamp(0., self.overflow);
        vec![]
    }

    pub fn key(&mut self, key: Key) -> Vec<Action> {
        match (key, self.page) {
            (Key::Escape, Page::Mixer | Page::Peek) => return vec![Action::Close],
            (Key::Escape, _) => {
                self.go_back();
                return vec![];
            }
            // These change a volume, and there is none on these pages.
            (Key::Less | Key::More | Key::Mute | Key::Route, Page::Settings | Page::News) => return vec![],
            _ => {}
        }
        let stops = self.stops();
        let at = self.focus.as_ref().and_then(|f| stops.iter().position(|s| s == f));
        let slider = match &self.focus {
            Some(hit @ Hit::App(_)) => hit.clone(),
            _ => Hit::Master,
        };
        match key {
            Key::Next => self.focus_on(&stops, at.map_or(0, |i| (i + 1) % stops.len())),
            Key::Back => self.focus_on(&stops, at.map_or(stops.len() - 1, |i| (i + stops.len() - 1) % stops.len())),
            Key::Less => return self.set(&slider, self.level(&slider).volume - 0.02),
            Key::More => return self.set(&slider, self.level(&slider).volume + 0.02),
            Key::Mute => return self.toggle(slider),
            Key::Press => {
                if let Some(hit) = self.focus.clone() {
                    return self.press(&hit);
                }
            }
            Key::Route => {
                if let Some(Hit::App(key)) = self.focus.clone()
                    && self.snap.outputs.len() > 1
                    && key != crate::apps::SYSTEM
                {
                    return self.press(&Hit::AppMore(key));
                }
            }
            Key::Escape => {}
        }
        vec![]
    }

    fn stops(&self) -> Vec<Hit> {
        self.layout().0.iter().flat_map(|item| self.stops_of(&item.part)).collect()
    }

    fn stops_of(&self, part: &Part) -> Vec<Hit> {
        match part {
            Part::Output => vec![Hit::Output],
            Part::Mic => vec![Hit::Mic],
            Part::Device(i) => vec![Hit::Device(self.snap.outputs[*i].id.clone())],
            Part::Master => vec![Hit::Master],
            Part::Heading => vec![Hit::Settings],
            Part::App(key) => vec![Hit::App(key.clone())],
            Part::Chips(key) => {
                let outputs = self.snap.outputs.iter().map(|d| Some(d.id.clone()));
                std::iter::once(None).chain(outputs).map(|to| Hit::Chip(key.clone(), to)).collect()
            }
            part => self.setting_stops(part),
        }
    }

    fn focus_on(&mut self, stops: &[Hit], at: usize) {
        self.focus = stops.get(at).cloned();
        let Some(focus) = &self.focus else { return };
        // Bring the row into view.
        let (items, height, _) = self.layout();
        let top = Self::list_top(&items);
        if let Some(item) = items.iter().find(|i| i.scrolls && self.stops_of(&i.part).contains(focus)) {
            let low = item.r.y + item.r.h + PAD - height;
            let high = item.r.y - top;
            // A version comes to the top, so that all about it can be read.
            let low = if matches!(item.part, Part::Release(_)) { high } else { low.max(0.).min(high) };
            self.scroll.to = self.scroll.to.clamp(low, high);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Key {
    Next,
    Back,
    Less,
    More,
    Mute,
    Press,
    Route,
    Escape,
}

/// The filled part of a row, from its left end.
fn bar(p: &mut dyn Painter, r: Rect, radius: f32, part: f32, color: Color) {
    let w = r.w * part;
    if w < 0.5 {
        return;
    }
    if w >= radius * 2. {
        return p.fill(Rect { w, ..r }, radius, color);
    }
    // Too short for its own round corners, so cut it out of the row. This costs far more to draw.
    p.clip(r, radius);
    p.fill(rect(r.x + w - r.w, r.y, r.w, r.h), radius, color);
    p.unclip();
}

fn mute(hit: &Hit, on: bool) -> Cmd {
    match hit {
        Hit::App(key) => Cmd::MuteApp(key.clone(), on),
        Hit::Mic => Cmd::MuteMic(on),
        _ => Cmd::MuteMaster(on),
    }
}

/// The number runs along with the bar.
fn percent(volume: f32) -> String {
    format!("{}%", (volume * 100.).round() as i32)
}

pub fn volume_glyph(level: Level) -> &'static str {
    match (level.volume * 100.).round() as i32 {
        _ if level.muted => "\u{E74F}",
        0 => "\u{E992}",
        1..=33 => "\u{E993}",
        34..=66 => "\u{E994}",
        _ => "\u{E995}",
    }
}

fn device_glyph(kind: Kind) -> &'static str {
    match kind {
        Kind::Speakers => "\u{E7F5}",
        Kind::Headphones => "\u{E7F6}",
        Kind::Screen => "\u{E7F4}",
        Kind::Calls => "\u{E95B}",
    }
}

/// Where the flyout goes: over the spot that was clicked, but always whole on that screen.
/// `screen` and `work` are the screen and the part the taskbar leaves free: left, top, right, bottom.
pub fn place(at: i32, size: (i32, i32), screen: [i32; 4], work: [i32; 4], scale: f32) -> (i32, i32) {
    let edge = (12. * scale) as i32;
    // Floating bars such as Smooth don't tell Windows about their space.
    let bar = if work[3] == screen[3] { (52. * scale) as i32 } else { 0 };
    let x = (at - size.0 / 2).min(work[2] - size.0 - edge).max(work[0] + edge);
    (x, work[3] - bar - edge - size.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Device;

    struct Blank;
    impl Painter for Blank {
        fn veil(&mut self, _: f32) {}
        fn fill(&mut self, _: Rect, _: f32, _: Color) {}
        fn stroke(&mut self, _: Rect, _: f32, _: f32, _: Color) {}
        fn text(&mut self, _: &str, _: Font, _: Align, _: Rect, _: Color) {}
        fn words(&mut self, _: &str, _: u32, _: Rect, _: Color) {}
        fn tall(&mut self, text: &str, _: u32, _: f32) -> f32 {
            16. * (1 + text.len() / 50) as f32
        }
        fn icon(&mut self, _: &App, _: Rect, _: f32) {}
        fn clip(&mut self, _: Rect, _: f32) {}
        fn unclip(&mut self) {}
    }

    fn app(name: &str, playing: bool) -> App {
        App {
            key: name.to_lowercase(),
            name: name.into(),
            icon: None,
            level: Level { volume: 0.5, muted: false },
            playing,
            device: "a".into(),
            route: None,
            system: name == crate::apps::SYSTEM,
        }
    }

    fn view(apps: Vec<App>) -> View {
        let device = |id: &str| Device { id: id.into(), name: id.into(), kind: Kind::Speakers };
        let mut v = View::new(theme(false, None, true));
        v.open(
            Snap {
                outputs: vec![device("a"), device("b")],
                output: Some(device("a")),
                master: Level { volume: 0.4, muted: false },
                mic: Some((device("m"), Level::default())),
                apps,
                ..Snap::default()
            },
            Page::Mixer,
        );
        v.frame(0.016, &Peaks::default(), &mut Blank);
        v
    }

    fn middle(v: &View, hit: &Hit) -> (f32, f32) {
        let r = v.hits.iter().find(|(_, h)| h == hit).expect("on screen").0;
        (r.x + r.w / 2., r.y + r.h / 2.)
    }

    fn sounds(actions: Vec<Action>) -> Vec<Cmd> {
        actions.into_iter().filter_map(|a| if let Action::Sound(c) = a { Some(c) } else { None }).collect()
    }

    #[test]
    fn a_spring_arrives_and_never_overshoots() {
        for rate in [30., 60., 144.] {
            let mut s = Spring { x: 0., v: 0., to: 1. };
            let mut last = 0.;
            for _ in 0..rate as i32 {
                s.step(1. / rate, 26.);
                assert!(s.x >= last && s.x <= 1.);
                last = s.x;
            }
            assert!(!s.moving(), "still moving at {rate}");
        }
    }

    #[test]
    fn playing_apps_come_first_and_rows_keep_their_place() {
        let mut v = view(vec![app("system", false), app("Zoom", false), app("Music", true), app("Browser", false)]);
        assert_eq!(v.order, ["music", "browser", "zoom", "system"]);
        let mut snap = v.snap.clone();
        snap.apps.iter_mut().for_each(|a| a.playing = a.name == "Zoom");
        snap.apps.push(app("Alarm", true));
        v.update(snap);
        assert_eq!(v.order, ["music", "browser", "zoom", "alarm", "system"]);
    }

    #[test]
    fn dragging_sets_the_volume_and_the_icon_mutes() {
        let mut v = view(vec![app("Music", true)]);
        let row = Hit::App("music".into());
        let (_, y) = middle(&v, &row);
        let sent = sounds(v.down(PAD + (WIDTH - PAD * 2.) * 0.8, y));
        assert!(matches!(&sent[..], [Cmd::App(k, x)] if k == "music" && (x - 0.8).abs() < 0.001));
        // Far outside to the right is still the end of the slider.
        assert!(matches!(&sounds(v.moved(2000., 0.))[..], [Cmd::App(_, x)] if *x == 1.));
        v.up();
        let sent = sounds(v.down(PAD + 8., y));
        assert!(matches!(&sent[..], [Cmd::MuteApp(k, true)] if k == "music"));
        // Moving a muted slider turns the sound on again.
        let sent = sounds(v.down(PAD + 100., y));
        assert!(matches!(&sent[..], [Cmd::MuteApp(_, false), Cmd::App(..)]));
    }

    #[test]
    fn the_shortcuts_step_the_volume_and_never_unmute_by_going_down() {
        let mut v = view(vec![]);
        let snap = |volume, muted| Snap { master: Level { volume, muted }, ..Snap::default() };
        let at = |to: f32| move |x: &f32| (x - to).abs() < 0.001;
        v.open(snap(0.45, false), Page::Peek);
        assert_eq!(v.height(), PAD * 2. + MASTER);
        // Held down, each step goes on from the last one, also before Windows has answered.
        assert!(matches!(&sounds(v.nudge(true))[..], [Cmd::Master(x)] if at(0.46)(x)));
        assert!(matches!(&sounds(v.nudge(true))[..], [Cmd::Master(x)] if at(0.48)(x)));
        v.open(snap(0.4, true), Page::Peek);
        assert!(matches!(&sounds(v.nudge(false))[..], [Cmd::Master(x)] if at(0.38)(x)));
        assert!(matches!(&sounds(v.nudge(true))[..], [Cmd::MuteMaster(false), Cmd::Master(x)] if at(0.4)(x)));
        v.open(snap(0.45, false), Page::Peek);
        assert!(matches!(&sounds(v.nudge(false))[..], [Cmd::Master(x)] if at(0.44)(x)));
        // Every even number is one step from the next, in both directions.
        for step in 1..50 {
            v.open(snap(step as f32 / 50., false), Page::Peek);
            assert!(matches!(&sounds(v.nudge(true))[..], [Cmd::Master(x)] if at((step + 1) as f32 / 50.)(x)));
            v.open(snap(step as f32 / 50., false), Page::Peek);
            assert!(matches!(&sounds(v.nudge(false))[..], [Cmd::Master(x)] if at((step - 1) as f32 / 50.)(x)));
        }
        v.open(snap(1., false), Page::Peek);
        assert!(v.nudge(true).is_empty());
        v.open(snap(0., false), Page::Peek);
        assert!(v.nudge(false).is_empty());
    }

    #[test]
    fn the_small_window_shows_the_app_in_front_or_else_everything() {
        let mut v = view(vec![]);
        let draw = |v: &mut View| (0..90).for_each(|_| _ = v.frame(0.016, &Peaks::default(), &mut Blank));
        let snap = Snap { apps: vec![app("Game", true)], master: Level { volume: 0.4, muted: false }, ..v.snap.clone() };
        let row = Hit::App("game".into());
        v.open(snap.clone(), Page::Peek);
        v.front = Some("game".into());
        draw(&mut v);
        assert_eq!(v.height(), PEEK);
        // It is a slider too, but there is no room for the outputs.
        assert!(v.hits.iter().any(|(_, h)| *h == row) && !v.hits.iter().any(|(_, h)| matches!(h, Hit::AppMore(_))));
        // The app ends, or the main volume is changed meanwhile.
        v.update(Snap { apps: vec![], ..snap });
        draw(&mut v);
        assert!(v.hits.iter().any(|(_, h)| *h == Hit::Master));
    }

    #[test]
    fn what_closes_fades_out_and_cannot_be_clicked() {
        let mut v = view(vec![app("Music", true)]);
        let draw = |v: &mut View, times| (0..times).for_each(|_| _ = v.frame(0.016, &Peaks::default(), &mut Blank));
        let device = Hit::Device("b".into());
        v.press(&Hit::Output);
        draw(&mut v, 60);
        assert!(v.hits.iter().any(|(_, h)| *h == device));
        v.press(&Hit::Output);
        draw(&mut v, 1);
        assert_eq!(v.gone.len(), 2);
        assert!(!v.hits.iter().any(|(_, h)| *h == device));
        // Opened again halfway, it is simply back.
        v.press(&Hit::Output);
        draw(&mut v, 1);
        assert!(v.gone.is_empty() && v.hits.iter().any(|(_, h)| *h == device));
        v.press(&Hit::Output);
        draw(&mut v, 60);
        assert!(v.gone.is_empty());
        // Without motion nothing lingers.
        v.motion = false;
        v.press(&Hit::Output);
        draw(&mut v, 1);
        v.press(&Hit::Output);
        draw(&mut v, 2);
        assert!(v.gone.is_empty() && !v.frame(0.016, &Peaks::default(), &mut Blank));
    }

    #[test]
    fn choosing_the_same_output_does_nothing() {
        let mut v = view(vec![]);
        v.press(&Hit::Output);
        assert!(v.press(&Hit::Device("a".into())).is_empty());
        assert!(matches!(&sounds(v.press(&Hit::Device("b".into())))[..], [Cmd::Default(id)] if id == "b"));
    }

    #[test]
    fn an_app_can_go_to_another_output_and_back() {
        let mut v = view(vec![app("Music", true)]);
        let to = |id: Option<&str>| Hit::Chip("music".into(), id.map(String::from));
        assert!(matches!(&sounds(v.press(&to(Some("b"))))[..], [Cmd::Route(_, Some(id))] if id == "b"));
        assert!(v.press(&to(Some("b"))).is_empty());
        assert!(matches!(&sounds(v.press(&to(None)))[..], [Cmd::Route(_, None)]));
    }

    #[test]
    fn a_long_list_scrolls_inside_the_flyout() {
        let mut v = view((0..30).map(|i| app(&format!("App {i:02}"), false)).collect());
        assert_eq!(v.height(), v.max_height);
        assert!(v.overflow > 500.);
        for _ in 0..40 {
            v.key(Key::Next);
        }
        for _ in 0..200 {
            v.frame(0.016, &Peaks::default(), &mut Blank);
        }
        let focus = v.focus.clone().unwrap();
        assert!(v.hits.iter().any(|(_, h)| *h == focus), "the chosen row is in view");
    }

    #[test]
    fn the_settings_open_change_and_close() {
        let mut v = view(vec![app("Music", true), app("Browser", false)]);
        let draw = |v: &mut View| {
            for _ in 0..200 {
                v.frame(0.016, &Peaks::default(), &mut Blank);
            }
        };
        v.press(&Hit::Settings);
        draw(&mut v);
        let (x, y) = middle(&v, &Hit::Switch(Switch::Remember));
        assert!(matches!(&v.down(x, y)[..], [Action::Change(Change::Remember(false))]));
        assert!(!v.settings.remember);
        // The keyboard reaches every part, and nothing here changes a volume.
        for _ in 0..v.stops().len() {
            v.key(Key::Next);
            draw(&mut v);
            let focus = v.focus.clone().unwrap();
            assert!(v.hits.iter().any(|(_, h)| *h == focus), "{focus:?} is in view");
            assert!(v.key(Key::More).is_empty());
        }
        assert!(v.key(Key::Escape).is_empty());
        assert!(matches!(&v.key(Key::Escape)[..], [Action::Close]));
    }

    #[test]
    fn only_a_copy_that_is_not_installed_offers_it() {
        let mut v = view(vec![app("Music", true)]);
        v.press(&Hit::Settings);
        assert!(!v.stops().contains(&Hit::Link(Link::Install)));
        v.settings.installed = false;
        v.turn_to(Page::Settings);
        assert!(v.stops().contains(&Hit::Link(Link::Install)));
        for _ in 0..200 {
            v.frame(0.016, &Peaks::default(), &mut Blank);
        }
        let (x, y) = middle(&v, &Hit::Link(Link::Install));
        assert!(matches!(&v.down(x, y)[..], [Action::Link(Link::Install)]));
    }

    #[test]
    fn the_changes_have_a_page_of_their_own() {
        let mut v = view(vec![app("Music", true)]);
        let draw = |v: &mut View| {
            for _ in 0..200 {
                v.frame(0.016, &Peaks::default(), &mut Blank);
            }
        };
        v.press(&Hit::Settings);
        // The arrow turns the page and asks nobody anything.
        assert!(v.press(&Hit::Link(Link::News)).is_empty());
        draw(&mut v);
        assert_eq!(v.page(), Page::News);
        assert_eq!(v.releases[0].version, env!("CARGO_PKG_VERSION"));
        for _ in 0..v.stops().len() {
            v.key(Key::Next);
            draw(&mut v);
            let focus = v.focus.clone().unwrap();
            assert!(v.hits.iter().any(|(_, h)| *h == focus), "{focus:?} is in view");
        }
        assert!(matches!(&v.press(&Hit::Link(Link::Web))[..], [Action::Link(Link::Web)]));
        // The button looks once, and is gone while it does.
        v.turn_to(Page::News);
        draw(&mut v);
        let (x, y) = middle(&v, &Hit::Link(Link::Update));
        assert!(matches!(&v.down(x, y)[..], [Action::Link(Link::Update)]));
        assert_eq!(v.search, Search::Looking);
        draw(&mut v);
        assert!(!v.stops().contains(&Hit::Link(Link::Update)) && !v.hits.iter().any(|(_, h)| *h == Hit::Link(Link::Update)));
        // A newer version stands above the others, and its button installs it.
        v.offer("9.8.7".into(), "## 9.8.7 - 2027-01-02\n### New\n- **Better** sound.");
        v.search = Search::Rest;
        assert_eq!((v.releases[0].version.as_str(), &v.releases[0].lines[1]), ("9.8.7", &Line::Point("Better sound.".into(), 6)));
        assert!(matches!(&v.press(&Hit::Link(Link::Update))[..], [Action::Link(Link::Update)]));
        assert_eq!(v.search, Search::Installing);
        // From here on it says what it does.
        assert_eq!(v.doing(), ("Connecting to GitHub".into(), Some(0.)));
        v.step = Some(Step::Fetching { got: 0, size: 752_872 });
        assert_eq!(v.doing(), ("Connecting to GitHub".into(), Some(0.)));
        v.step = Some(Step::Fetching { got: 376_436, size: 752_872 });
        assert_eq!(v.doing(), ("Downloading, 367 of 735 KB".into(), Some(0.5)));
        v.step = Some(Step::Checking(Instant::now()));
        assert_eq!(v.doing(), ("Checking that the new version starts".into(), None));
        v.step = Some(Step::Checking(Instant::now() - Duration::from_secs(7)));
        assert_eq!(v.doing(), ("Checking that it starts, 7 s so far".into(), None));
        draw(&mut v);
        v.key(Key::Escape);
        assert_eq!(v.page(), Page::Settings);
        v.key(Key::Escape);
        assert_eq!(v.page(), Page::Mixer);
    }

    #[test]
    fn a_hidden_app_leaves_the_list_and_can_come_back() {
        let mut v = view(vec![app("Music", true), app("Browser", false)]);
        let music = Hit::Known("music".into(), "Music".into());
        v.press(&Hit::Settings);
        v.press(&music);
        // It can be shown again even when it is not running.
        let mut snap = v.snap.clone();
        snap.apps.retain(|a| a.key != "music");
        v.update(snap.clone());
        assert!(v.stops().contains(&music));
        v.press(&Hit::Back);
        snap.apps.push(app("Music", true));
        v.update(snap);
        assert_eq!(v.order, ["browser"]);
        v.press(&Hit::Settings);
        v.press(&music);
        v.press(&Hit::Back);
        assert_eq!(v.order, ["browser", "music"]);
    }

    #[test]
    fn the_flyout_stays_on_its_screen() {
        let screen = [0, 0, 1920, 1080];
        let work = [0, 0, 1920, 1032];
        assert_eq!(place(1900, (400, 500), screen, work, 1.), (1508, 520));
        assert_eq!(place(5, (400, 500), screen, work, 1.).0, 12);
        // No space kept for a taskbar: stay above the floating one.
        assert_eq!(place(960, (400, 500), screen, screen, 1.).1, 516);
        let left = [-1920, 0, 0, 1080];
        assert_eq!(place(-1900, (400, 500), left, left, 1.).0, -1908);
    }

    #[test]
    fn without_glass_nothing_shines_through() {
        for light in [false, true] {
            assert!(theme(light, None, true).glass.3 < 1.);
            assert_eq!(theme(light, None, false).glass.3, 1.);
        }
    }

    /// Nothing that people or Windows can do in any order may break the view.
    #[test]
    fn any_order_of_clicks_keys_and_changes_is_fine() {
        let mut seed = 7u64;
        let mut any = move |below: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % below
        };
        let names = [
            "Music",
            "Browser",
            "system",
            "Zoom",
            "Game",
            "Übersetzer \u{1F3B5}",
            "",
            "A very long name that fits nowhere at all",
        ];
        let mut v = view(vec![app("Music", true)]);
        for step in 0..60_000 {
            let (x, y) = (any(420) as f32 - 28., any(760) as f32 - 28.);
            let actions = match any(16) {
                0 => {
                    let mut snap = v.snap.clone();
                    snap.apps.clear();
                    for name in names {
                        if any(2) == 0 {
                            snap.apps.push(app(name, any(2) == 0));
                        }
                    }
                    if any(4) == 0 {
                        snap.outputs.clear();
                        (snap.output, snap.mic) = (None, None);
                    } else {
                        let device = Device { id: format!("d{}", any(9)), name: "Speakers".into(), kind: Kind::Calls };
                        snap.output = (any(3) > 0).then(|| device.clone());
                        snap.outputs = vec![device; any(9)];
                    }
                    v.update(snap);
                    vec![]
                }
                1 => {
                    v.max_height = 90. + any(700) as f32;
                    v.motion = any(2) == 0;
                    vec![]
                }
                2 => {
                    v.turn_to([Page::Mixer, Page::Settings, Page::News, Page::Peek][any(4)]);
                    vec![]
                }
                3 => {
                    v.search = [Search::Rest, Search::Installing, Search::Failed("why".into())][any(3)].clone();
                    v.step =
                        [None, Some(Step::Fetching { got: any(9), size: any(5) }), Some(Step::Checking(Instant::now()))][any(3)];
                    vec![]
                }
                4 => {
                    v.open(v.snap.clone(), [Page::Mixer, Page::Peek][any(2)]);
                    v.front = v.snap.apps.first().map(|a| a.key.clone());
                    vec![]
                }
                5 => {
                    v.left();
                    vec![]
                }
                6 | 7 => v.down(x, y),
                8 | 9 => v.moved(x, y),
                10 => {
                    v.up();
                    vec![]
                }
                11 => v.wheel(any(9) as f32 - 4.),
                _ => v.key([Key::Next, Key::Back, Key::Less, Key::More, Key::Mute, Key::Press, Key::Route, Key::Escape][any(8)]),
            };
            for sound in sounds(actions) {
                if let Cmd::Master(to) | Cmd::App(_, to) = sound {
                    assert!((0. ..=1.).contains(&to), "volume {to} in step {step}");
                }
            }
            v.frame(0.001 * any(60) as f32, &Peaks::default(), &mut Blank);
            assert!(v.height().is_finite() && v.scroll.x.is_finite() && v.overflow.is_finite(), "step {step}");
            assert!(v.hits.iter().all(|(r, _)| [r.x, r.y, r.w, r.h].iter().all(|n| n.is_finite())), "step {step}");
        }
    }
}
