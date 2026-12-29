//! The settings, as a second page of the flyout.

use super::*;
use crate::settings::{Accent, Change, Look, SHORTCUTS, Size, Which};

const ROW: f32 = 44.;
/// Swell's own colour first.
pub const COLOURS: [Option<u32>; 7] =
    [None, Some(0x4FD1C5), Some(0x7BD88F), Some(0xF5B84B), Some(0xFF8A7A), Some(0xF28AC9), Some(0xB69CFF)];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Switch {
    Start,
    Remember,
    Updates,
    WindowsColour,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Link {
    Update,
    Mixer,
    Sound,
}

impl View {
    pub fn turn_to(&mut self, page: Page) {
        self.page = page;
        self.listening = None;
        self.focus = None;
        self.drag = None;
        self.route_open = None;
        self.devices_open = false;
        self.hits.clear();
        self.anim.clear();
        self.scroll = Spring::at(0.);
        let snap = std::mem::take(&mut self.snap);
        self.update(snap);
    }

    /// Every app that can be shown or hidden: those here now, and the hidden ones that are not running.
    fn known_apps(&self) -> Vec<(String, String)> {
        let mut all: Vec<_> = self.snap.apps.iter().map(|a| (a.key.clone(), a.name.clone())).collect();
        for (key, name) in &self.settings.hidden {
            if self.app(key).is_none() {
                all.push((key.clone(), name.clone()));
            }
        }
        all.sort_by_key(|(key, name)| (key == crate::apps::SYSTEM, name.to_lowercase()));
        all
    }

    pub(super) fn settings_layout(&self) -> (Vec<Item>, f32, f32) {
        let mut items = vec![];
        let inner = WIDTH - PAD * 2.;
        items.push(Item { part: Part::Back, r: rect(PAD, PAD, inner, 32.), scrolls: false });
        let top = PAD + 40.;
        let mut y = top;
        let mut add = |part: Part, h: f32, gap: f32| {
            items.push(Item { part, r: rect(PAD, y, inner, h), scrolls: true });
            y += h + gap;
        };
        add(Part::Title("General"), 24., 4.);
        add(Part::Switch(Switch::Start), ROW, 6.);
        add(Part::Switch(Switch::Remember), ROW, 6.);
        add(Part::Switch(Switch::Updates), ROW, 6.);
        add(Part::Link(Link::Update), ROW, 10.);
        add(Part::Title("Look"), 24., 4.);
        add(Part::Looks, ROW, 6.);
        add(Part::Sizes, ROW, 6.);
        add(Part::Colours, ROW, 6.);
        add(Part::Switch(Switch::WindowsColour), ROW, 10.);
        add(Part::Title("Shortcuts"), 24., 4.);
        SHORTCUTS.into_iter().for_each(|which| add(Part::Keys(which), ROW, 6.));
        let apps = self.known_apps();
        if !apps.is_empty() {
            add(Part::Title("Apps in the list"), 24., 4.);
            apps.into_iter().for_each(|(key, name)| add(Part::Known(key, name), ROW, 6.));
        }
        add(Part::Title("Windows"), 24., 4.);
        add(Part::Link(Link::Mixer), ROW, 6.);
        add(Part::Link(Link::Sound), ROW, 0.);
        let whole = y + PAD;
        let height = whole.min(self.max_height).max(top);
        (items, height, whole - height)
    }

    fn is_on(&self, switch: Switch) -> bool {
        match switch {
            Switch::Start => self.settings.start,
            Switch::Remember => self.settings.remember,
            Switch::Updates => self.settings.updates,
            Switch::WindowsColour => self.settings.accent == Accent::Windows,
        }
    }

    pub(super) fn draw_setting(&mut self, part: &Part, r: Rect, a: f32, dt: f32, p: &mut dyn Painter, within: Rect) {
        let t = self.theme;
        match part {
            Part::Back => {
                let hover = self.hover(&Hit::Back, dt);
                let button = rect(r.x, r.y, 32., 32.);
                p.fill(button, 16., t.hover.fade(hover * 1.6));
                p.text("\u{E72B}", Font::GlyphSmall, Align::Center, button, t.quiet.mix(t.text, hover));
                p.text("Settings", Font::Title, Align::Left, rect(r.x + 40., r.y, 160., r.h), t.text);
                let version = concat!("Swell ", env!("CARGO_PKG_VERSION"));
                p.text(version, Font::Small, Align::Right, rect(r.x + 160., r.y, r.w - 164., r.h), t.quiet);
                self.hits.push((button, Hit::Back));
                self.ring(p, button, 16., &Hit::Back);
            }
            Part::Title(text) => p.text(text, Font::Small, Align::Left, rect(r.x + 4., r.y, r.w, r.h), t.quiet.fade(a)),
            Part::Switch(switch) => {
                let name = match switch {
                    Switch::Start => "Start with Windows",
                    Switch::Remember => "Remember the volume of each app",
                    Switch::Updates => "Look for updates by itself",
                    Switch::WindowsColour => "Use the Windows accent colour",
                };
                let on = self.is_on(*switch);
                self.switch_row(p, r, Hit::Switch(*switch), name, 14., on, a, dt, within);
            }
            Part::Known(key, name) => {
                let app = self.app(key).cloned();
                let on = !self.settings.hidden.contains_key(key);
                self.switch_row(p, r, Hit::Known(key.clone(), name.clone()), name, 44., on, a, dt, within);
                let icon = rect(r.x + 10., r.y + 10., 24., 24.);
                match app.filter(|app| app.icon.is_some()) {
                    Some(app) => p.icon(&app, icon, a),
                    None => {
                        let glyph = if key == crate::apps::SYSTEM { "\u{E7F5}" } else { "\u{E8D6}" };
                        p.text(glyph, Font::Glyph, Align::Center, icon.inset(-4.), t.text.fade(a));
                    }
                }
            }
            Part::Looks => {
                let all = [(Look::Windows, "Windows"), (Look::Light, "Light"), (Look::Dark, "Dark")];
                let now = self.settings.look;
                self.choices(p, r, "Theme", all.map(|(look, name)| (Hit::Look(look), name, look == now)), a, dt, within);
            }
            Part::Sizes => {
                let all = [(Size::Small, "Small"), (Size::Normal, "Normal"), (Size::Large, "Large")];
                let now = self.settings.size;
                self.choices(p, r, "Size", all.map(|(size, name)| (Hit::Size(size), name, size == now)), a, dt, within);
            }
            Part::Colours => {
                p.fill(r, 15., t.tile.fade(a));
                p.text("Colour", Font::Body, Align::Left, rect(r.x + 14., r.y, 70., r.h), t.text.fade(a));
                for (i, colour) in COLOURS.into_iter().enumerate() {
                    let back = (COLOURS.len() - i) as f32 * 34.;
                    let place = rect(r.x + r.w - 6. - back, r.y + 5., 34., 34.);
                    let accent = colour.map_or(Accent::Swell, Accent::Own);
                    let hit = Hit::Colour(accent);
                    let hover = self.hover(&hit, dt);
                    let on = self.glide(format!("on {hit:?}"), (self.settings.accent == accent) as u8 as f32, 0., dt, 26.);
                    let ink = Color::hex(colour.unwrap_or(SWELL), a);
                    p.stroke(place.inset(3.5), 14., 2., ink.fade(on.max(hover * 0.4)));
                    p.fill(place.inset(7.), 10., ink);
                    self.push_within(place, hit.clone(), within);
                    self.ring(p, place, 17., &hit);
                }
            }
            Part::Keys(which) => self.keys_row(p, *which, r, a, dt, within),
            Part::Link(link) => {
                let hit = Hit::Link(*link);
                let hover = self.hover(&hit, dt);
                let name = match (link, &self.offer) {
                    (Link::Update, Some(version)) => format!("Update to Swell {version}"),
                    (Link::Update, None) => "Look for updates now".into(),
                    (Link::Mixer, _) => "Volume mixer of Windows".into(),
                    (Link::Sound, _) => "Sound settings of Windows".into(),
                };
                let new = *link == Link::Update && self.offer.is_some();
                p.fill(r, 15., if new { t.accent.fade(0.24) } else { t.tile }.fade(a));
                p.fill(r, 15., t.hover.fade(hover * a));
                p.text(&name, Font::Body, Align::Left, rect(r.x + 14., r.y, r.w - 60., r.h), t.text.fade(a));
                let arrow = rect(r.x + r.w - 38., r.y, 28., r.h);
                p.text("\u{E76C}", Font::GlyphSmall, Align::Center, arrow, t.quiet.fade(a));
                self.push_within(r, hit.clone(), within);
                self.ring(p, r, 15., &hit);
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn switch_row(
        &mut self,
        p: &mut dyn Painter,
        r: Rect,
        hit: Hit,
        name: &str,
        left: f32,
        on: bool,
        a: f32,
        dt: f32,
        within: Rect,
    ) {
        let t = self.theme;
        let hover = self.hover(&hit, dt);
        let on = self.glide(format!("on {hit:?}"), on as u8 as f32, on as u8 as f32, dt, 30.);
        p.fill(r, 15., t.tile.fade(a));
        p.fill(r, 15., t.hover.fade(hover * a));
        p.text(name, Font::Body, Align::Left, rect(r.x + left, r.y, r.w - left - 64., r.h), t.text.fade(a));
        let track = rect(r.x + r.w - 52., r.y + 11., 40., 22.);
        p.fill(track, 11., t.quiet.fade(0.35).mix(t.accent, on).fade(a));
        let knob = rect(track.x + 3. + 18. * on, track.y + 3., 16., 16.);
        p.fill(knob, 8., Color::hex(0xFFFFFF, 1.).mix(t.ink, on).fade(a));
        self.push_within(r, hit.clone(), within);
        self.ring(p, r, 15., &hit);
    }

    #[allow(clippy::too_many_arguments)]
    fn choices(&mut self, p: &mut dyn Painter, r: Rect, name: &str, all: [(Hit, &str, bool); 3], a: f32, dt: f32, within: Rect) {
        let t = self.theme;
        p.fill(r, 15., t.tile.fade(a));
        p.text(name, Font::Body, Align::Left, rect(r.x + 14., r.y, 70., r.h), t.text.fade(a));
        for (i, (hit, name, on)) in all.into_iter().enumerate() {
            let c = rect(r.x + r.w - 7. - (3 - i) as f32 * 80., r.y + 7., 78., 30.);
            let hover = self.hover(&hit, dt);
            let on = self.glide(format!("on {hit:?}"), on as u8 as f32, on as u8 as f32, dt, 26.);
            p.fill(c, 15., t.accent.fade(on * a));
            p.fill(c, 15., t.hover.fade(hover * a));
            p.text(name, Font::Small, Align::Center, c, t.text.mix(t.ink, on).fade(a));
            self.push_within(c, hit.clone(), within);
            self.ring(p, c, 15., &hit);
        }
    }

    fn keys_row(&mut self, p: &mut dyn Painter, which: Which, r: Rect, a: f32, dt: f32, within: Rect) {
        let t = self.theme;
        let hit = Hit::Keys(which);
        let hover = self.hover(&hit, dt);
        let keys = self.settings.keys[which as usize].clone();
        let listening = self.listening == Some(which);
        let name = match which {
            Which::Open => "Open Swell",
            Which::Mute => "Mute everything",
        };
        p.fill(r, 15., t.tile.fade(a));
        p.fill(r, 15., t.hover.fade(hover * a));
        let words = rect(r.x + 14., r.y, 160., r.h);
        let problem = if listening && self.wrong_keys {
            Some("Add Ctrl or Alt")
        } else if !listening && keys.code != 0 && self.taken[which as usize] {
            Some("Another program has these")
        } else {
            None
        };
        match problem {
            Some(problem) => {
                p.text(name, Font::Body, Align::Left, Rect { y: r.y + 5., h: 19., ..words }, t.text.fade(a));
                p.text(problem, Font::Small, Align::Left, Rect { y: r.y + 22., h: 16., ..words }, t.quiet.fade(a));
            }
            None => p.text(name, Font::Body, Align::Left, words, t.text.fade(a)),
        }
        let set = keys.code != 0 && !listening;
        let pill = rect(r.x + 174., r.y + 7., r.w - 174. - if set { 38. } else { 7. }, 30.);
        let text = match () {
            _ if listening => "Press the keys",
            _ if set => &keys.name,
            _ => "Choose keys",
        };
        p.fill(pill, 15., if listening { t.accent } else { t.tile }.fade(a));
        p.text(text, Font::Small, Align::Center, pill.inset(4.), if listening { t.ink } else { t.text }.fade(a));
        self.push_within(r, hit.clone(), within);
        self.ring(p, r, 15., &hit);
        if set {
            let hit = Hit::NoKeys(which);
            let hover = self.hover(&hit, dt);
            let button = rect(r.x + r.w - 36., r.y + 7., 30., 30.);
            p.fill(button, 15., t.hover.fade(hover * 1.6 * a));
            p.text("\u{E711}", Font::GlyphSmall, Align::Center, button, t.quiet.mix(t.text, hover).fade(a));
            self.push_within(button, hit.clone(), within);
            self.ring(p, button, 15., &hit);
        }
    }

    /// What Tab reaches in this part.
    pub(super) fn setting_stops(&self, part: &Part) -> Vec<Hit> {
        match part {
            Part::Back => vec![Hit::Back],
            Part::Switch(switch) => vec![Hit::Switch(*switch)],
            Part::Looks => [Look::Windows, Look::Light, Look::Dark].map(Hit::Look).to_vec(),
            Part::Sizes => [Size::Small, Size::Normal, Size::Large].map(Hit::Size).to_vec(),
            Part::Colours => COLOURS.iter().map(|c| Hit::Colour(c.map_or(Accent::Swell, Accent::Own))).collect(),
            Part::Keys(which) if self.settings.keys[*which as usize].code != 0 => vec![Hit::Keys(*which), Hit::NoKeys(*which)],
            Part::Keys(which) => vec![Hit::Keys(*which)],
            Part::Known(key, name) => vec![Hit::Known(key.clone(), name.clone())],
            Part::Link(link) => vec![Hit::Link(*link)],
            _ => vec![],
        }
    }

    pub(super) fn press_setting(&mut self, hit: &Hit) -> Vec<Action> {
        let change = match hit.clone() {
            Hit::Back => {
                self.turn_to(Page::Mixer);
                return vec![];
            }
            Hit::Link(link) => return vec![Action::Link(link)],
            Hit::Keys(which) => {
                self.listening = Some(which);
                self.wrong_keys = false;
                return vec![];
            }
            Hit::Switch(switch) => {
                let on = !self.is_on(switch);
                match switch {
                    Switch::Start => Change::Start(on),
                    Switch::Remember => Change::Remember(on),
                    Switch::Updates => Change::Updates(on),
                    Switch::WindowsColour => Change::Accent(if on { Accent::Windows } else { Accent::Swell }),
                }
            }
            Hit::Look(look) => Change::Look(look),
            Hit::Size(size) => Change::Size(size),
            Hit::Colour(accent) => Change::Accent(accent),
            Hit::NoKeys(which) => Change::Keys(which, Default::default()),
            Hit::Known(key, _) if self.settings.hidden.contains_key(&key) => Change::Unhide(key),
            Hit::Known(key, name) => Change::Hide(key, name),
            _ => return vec![],
        };
        self.change(change)
    }

    pub fn change(&mut self, change: Change) -> Vec<Action> {
        self.settings.change(&change);
        vec![Action::Change(change)]
    }
}
