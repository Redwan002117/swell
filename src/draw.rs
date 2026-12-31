//! Drawing straight on the graphics chip: Direct2D for the content, the Windows compositor for the
//! blurred glass behind it and for the open and close movement.

use crate::audio::App;
use crate::pace;
use crate::ui::{Align, Color, Font, Painter, RADIUS, Rect, Theme};
use std::collections::HashMap;
use windows::System::DispatcherQueueController;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionRoundedRectangleGeometry, Compositor, ContainerVisual, SpriteVisual};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::WinRT::Composition::*;
use windows::Win32::System::WinRT::*;
use windows::core::*;
use windows_numerics::{Matrix3x2, Vector2, Vector3};

/// Room around the flyout for its shadow.
pub const MARGIN: f32 = 28.;
/// How long the bars of the icon are to each other. At 86% it is the picture in `assets`.
const ICON_BARS: [f32; 3] = [1., 0.58, 0.79];

/// The words, the font, the side they start from, and the size of their place.
type Text = (String, u8, u8, u32, u32);

pub struct Gfx {
    // Dropped from top to bottom: the queue must outlive the compositor's objects.
    icons: HashMap<String, (usize, ID2D1Bitmap1)>,
    clips: Vec<bool>,
    /// Text that was drawn before, so it is not measured again 60 times a second.
    texts: HashMap<Text, (IDWriteTextLayout, u32)>,
    turn: u32,
    /// How much of everything that is drawn can be seen.
    veil: f32,
    glass_at: Rect,
    brush: ID2D1SolidColorBrush,
    context: ID2D1DeviceContext,
    factory: ID2D1Factory1,
    write: IDWriteFactory,
    fonts: HashMap<(u8, u8), IDWriteTextFormat>,
    swap: IDXGISwapChain1,
    /// The blur behind the panel, and its shape. Where Windows has no blur there is no layer for it either.
    glass: Option<(SpriteVisual, CompositionRoundedRectangleGeometry)>,
    /// The processor draws, because there is no graphics driver that works.
    pub software: bool,
    root: ContainerVisual,
    _content: SpriteVisual,
    target: Option<DesktopWindowTarget>,
    _compositor: Compositor,
    scale: f32,
    /// Size of the drawing in real pixels.
    size: (u32, u32),
}

/// What the compositor needs once per thread, for as long as anything is drawn.
pub fn queue() -> Result<DispatcherQueueController> {
    unsafe {
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })
    }
}

impl Gfx {
    /// The thread needs a `queue` before, and the window can only belong to one of these at a time.
    pub fn new(window: HWND, size: (u32, u32), scale: f32) -> Result<Self> {
        unsafe {
            let (device, software) = device()?;
            let dxgi: IDXGIDevice = device.cast()?;
            let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let context = factory.CreateDevice(&dxgi)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            context.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let brush = context.CreateSolidColorBrush(&D2D1_COLOR_F::default(), None)?;

            let makers: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            let swap = makers.CreateSwapChainForComposition(
                &device,
                &DXGI_SWAP_CHAIN_DESC1 {
                    Width: size.0,
                    Height: size.1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                    ..Default::default()
                },
                None,
            )?;

            let compositor = Compositor::new()?;
            let target = compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(window, true)?;
            let root = compositor.CreateContainerVisual()?;
            target.SetRoot(&root)?;
            // Windows 10 shows nothing behind this window, so the panel itself is solid there (`ui::theme`).
            let glass = if crate::glass() {
                let glass = compositor.CreateSpriteVisual()?;
                glass.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
                let shape = compositor.CreateRoundedRectangleGeometry()?;
                glass.SetClip(&compositor.CreateGeometricClipWithGeometry(&shape)?)?;
                root.Children()?.InsertAtBottom(&glass)?;
                Some((glass, shape))
            } else {
                None
            };
            let content = compositor.CreateSpriteVisual()?;
            let surface = compositor.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(&swap)?;
            content.SetBrush(&compositor.CreateSurfaceBrushWithSurface(&surface)?)?;
            content.SetRelativeSizeAdjustment(Vector2 { x: 1., y: 1. })?;
            root.Children()?.InsertAtTop(&content)?;

            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let glyphs = pick(&write, &["Segoe Fluent Icons", "Segoe MDL2 Assets"])?;
            let words = pick(&write, &["Segoe UI Variable Text", "Segoe UI"])?;
            let mut fonts = HashMap::new();
            for font in [Font::Title, Font::Body, Font::Small, Font::Glyph, Font::GlyphSmall] {
                for align in [Align::Left, Align::Center, Align::Right] {
                    fonts.insert((font as u8, align as u8), format(&write, font, align, &words, &glyphs)?);
                }
            }
            let mut me = Self {
                icons: HashMap::new(),
                clips: vec![],
                texts: HashMap::new(),
                turn: 0,
                veil: 1.,
                glass_at: Rect::default(),
                brush,
                context,
                factory,
                write,
                fonts,
                swap,
                glass,
                software,
                root,
                _content: content,
                target: Some(target),
                _compositor: compositor,
                scale,
                size,
            };
            me.fit(size, scale)?;
            Ok(me)
        }
    }

    /// Gives the window free for a new one.
    pub fn let_go(&mut self) {
        self.target = None;
    }

    /// Another screen can have another scale.
    pub fn fit(&mut self, size: (u32, u32), scale: f32) -> Result<()> {
        unsafe {
            self.context.SetTarget(None);
            if size != self.size {
                self.swap.ResizeBuffers(0, size.0, size.1, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?;
            }
            (self.size, self.scale) = (size, scale);
            let dpi = 96. * scale;
            let back: IDXGISurface = self.swap.GetBuffer(0)?;
            let bitmap = self.context.CreateBitmapFromDxgiSurface(
                &back,
                Some(&D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: premultiplied(),
                    dpiX: dpi,
                    dpiY: dpi,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                }),
            )?;
            self.context.SetTarget(&bitmap);
            self.context.SetDpi(dpi, dpi);
        }
        self.glass_at = Rect::default();
        self.root.SetSize(Vector2 { x: size.0 as f32, y: size.1 as f32 })
    }

    /// `shown` goes from 0 (gone) to 1 (open).
    pub fn pose(&self, shown: f32) -> Result<()> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let small = 0.96 + 0.04 * shown;
        self.root.SetOpacity(shown.clamp(0., 1.))?;
        self.root.SetCenterPoint(Vector3 { x: w / 2., y: h - MARGIN * self.scale, z: 0. })?;
        self.root.SetScale(Vector3 { x: small, y: small, z: 1. })?;
        self.root.SetOffset(Vector3 { x: 0., y: (1. - shown) * 14. * self.scale, z: 0. })
    }

    /// Draws one picture. `panel` is the flyout inside the window.
    pub fn paint(&mut self, panel: Rect, theme: &Theme, content: impl FnOnce(&mut Self)) -> Result<()> {
        let s = self.scale;
        if let Some((glass, shape)) = &self.glass
            && self.glass_at != panel
        {
            glass.SetOffset(Vector3 { x: panel.x * s, y: panel.y * s, z: 0. })?;
            glass.SetSize(Vector2 { x: panel.w * s, y: panel.h * s })?;
            let corner = Vector2 { x: RADIUS * s, y: RADIUS * s };
            shape.SetSize(Vector2 { x: panel.w * s, y: panel.h * s })?;
            shape.SetCornerRadius(corner)?;
            self.glass_at = panel;
        }
        unsafe {
            self.context.BeginDraw();
            self.context.SetTransform(&Matrix3x2::identity());
            self.context.Clear(Some(&D2D1_COLOR_F::default()));
            self.context.SetTransform(&Matrix3x2::translation(panel.x, panel.y));
            let whole = Rect { x: 0., y: 0., ..panel };
            // The shadow: thin rings that fade out, a little lower than the flyout. Half as many look almost the same.
            let step = if pace::calm() { 2 } else { 1 };
            for i in (0..22).step_by(step) {
                let far = i as f32 + 0.5 * step as f32;
                let left = 1. - far / 22.;
                let ring = Rect { x: -far, y: -far + 3., w: whole.w + far * 2., h: whole.h + far * 2. };
                if ring.y + ring.h < whole.h + MARGIN {
                    self.stroke(ring, RADIUS + far, step as f32 + 0.1, Color(0., 0., 0., 0.22 * left * left * left));
                }
            }
            self.fill(whole, RADIUS, theme.glass);
            content(self);
            let line = 1. / s;
            let edge = Rect { x: line / 2., y: line / 2., w: whole.w - line, h: whole.h - line };
            self.stroke(edge, RADIUS - line / 2., line, theme.edge);
            self.context.EndDraw(None, None)?;
            self.turn = self.turn.wrapping_add(1);
            if self.texts.len() > 160 {
                let turn = self.turn;
                self.texts.retain(|_, (_, used)| turn.wrapping_sub(*used) < 60);
            }
            self.swap.Present(1, DXGI_PRESENT(0)).ok()
        }
    }

    /// Swell's own icon for the tray. Its bars show the volume, and a line through it says that nothing is heard.
    pub fn tray_picture(&self, volume: Option<f32>, size: u32) -> Result<Vec<u8>> {
        unsafe {
            let about = |options| D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: premultiplied(),
                dpiX: 96.,
                dpiY: 96.,
                bitmapOptions: options,
                ..Default::default()
            };
            let square = D2D_SIZE_U { width: size, height: size };
            let canvas = self.context.CreateBitmap(square, None, 0, &about(D2D1_BITMAP_OPTIONS_TARGET))?;
            let copy = self.context.CreateBitmap(
                square,
                None,
                0,
                &about(D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW),
            )?;
            let before = self.context.GetTarget()?;
            let (mut x, mut y) = (0., 0.);
            self.context.GetDpi(&mut x, &mut y);
            self.context.SetTarget(&canvas);
            self.context.SetDpi(96., 96.);
            self.context.BeginDraw();
            self.context.SetTransform(&Matrix3x2::identity());
            self.context.Clear(Some(&D2D1_COLOR_F::default()));
            let all = size as f32;
            let bar = |x: f32, y: f32, w: f32, h: f32, round: f32, color| {
                self.ink(color);
                let rect = D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h };
                self.context.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect, radiusX: round, radiusY: round }, &self.brush);
            };
            bar(0., 0., all, all, all * 0.27, Color(0.094, 0.106, 0.141, 1.));
            // Whole pixels, or the bars blur at this size.
            let (thick, gap, side) = ((all * 0.18).round(), (all * 0.08).round().max(1.), (all * 0.14).round());
            let (top, wide) = (((all - thick * 3. - gap * 2.) / 2.).round(), all - side * 2.);
            for (i, part) in ICON_BARS.into_iter().enumerate() {
                let y = top + i as f32 * (thick + gap);
                bar(side, y, wide, thick, thick / 2., Color(0.29, 0.31, 0.39, 1.));
                if let Some(volume) = volume.filter(|v| *v > 0.) {
                    let long = (wide * volume * part).max(thick);
                    bar(side, y, long, thick, thick / 2., Color(0.50, 0.65, 1., 1.));
                }
            }
            if volume.is_none() {
                let line = |width: f32, color| {
                    self.ink(color);
                    let (a, b) = (all * 0.2, all * 0.8);
                    let (from, to) = (Vector2 { x: a, y: a }, Vector2 { x: b, y: b });
                    self.context.DrawLine(from, to, &self.brush, width, None);
                };
                line(all * 0.24, Color(0.094, 0.106, 0.141, 1.));
                line(all * 0.11, Color(1., 1., 1., 1.));
            }
            let drawn = self.context.EndDraw(None, None);
            self.context.SetTarget(&before);
            self.context.SetDpi(x, y);
            drawn?;
            copy.CopyFromBitmap(None, &canvas, None)?;
            let map = copy.Map(D2D1_MAP_OPTIONS_READ)?;
            let line = size as usize * 4;
            let mut pixels = Vec::with_capacity(line * size as usize);
            for row in 0..size as usize {
                pixels.extend_from_slice(std::slice::from_raw_parts(map.bits.add(row * map.pitch as usize), line));
            }
            copy.Unmap()?;
            Ok(pixels)
        }
    }

    fn ink(&self, c: Color) {
        unsafe { self.brush.SetColor(&D2D1_COLOR_F { r: c.0, g: c.1, b: c.2, a: c.3 * self.veil }) }
    }
}

/// Marks text over several lines among the kept ones, where others have their font.
const LINES: u8 = u8::MAX;

impl Gfx {
    /// Text over as many lines as it needs, kept like the short ones.
    fn lines(&mut self, text: &str, bold: u32, width: f32) -> Option<&IDWriteTextLayout> {
        let key = (text.to_string(), LINES, 0, width.to_bits(), bold);
        if !self.texts.contains_key(&key) {
            let letters: Vec<u16> = text.encode_utf16().collect();
            let format = &self.fonts[&(Font::Small as u8, Align::Left as u8)];
            let made = unsafe {
                let layout = self.write.CreateTextLayout(&letters, format, width, 10_000.).ok()?;
                layout.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP).ok()?;
                layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR).ok()?;
                let _ = layout.SetFontWeight(DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_RANGE { startPosition: 0, length: bold });
                layout
            };
            self.texts.insert(key.clone(), (made, 0));
        }
        let (layout, used) = self.texts.get_mut(&key)?;
        *used = self.turn;
        Some(layout)
    }
}

impl Painter for Gfx {
    fn veil(&mut self, seen: f32) {
        self.veil = seen;
    }

    fn fill(&mut self, r: Rect, radius: f32, color: Color) {
        if color.3 > 0.002 && r.w > 0. && r.h > 0. {
            self.ink(color);
            unsafe { self.context.FillRoundedRectangle(&round(r, radius), &self.brush) }
        }
    }

    fn stroke(&mut self, r: Rect, radius: f32, width: f32, color: Color) {
        self.ink(color);
        unsafe { self.context.DrawRoundedRectangle(&round(r, radius), &self.brush, width, None) }
    }

    fn text(&mut self, text: &str, font: Font, align: Align, r: Rect, color: Color) {
        if color.3 < 0.01 || r.w <= 0. {
            return;
        }
        let key = (text.to_string(), font as u8, align as u8, r.w.to_bits(), r.h.to_bits());
        if !self.texts.contains_key(&key) {
            let letters: Vec<u16> = text.encode_utf16().collect();
            let format = &self.fonts[&(key.1, key.2)];
            let Ok(made) = (unsafe { self.write.CreateTextLayout(&letters, format, r.w, r.h) }) else { return };
            self.texts.insert(key.clone(), (made, 0));
        }
        self.ink(color);
        let turn = self.turn;
        let Some((layout, used)) = self.texts.get_mut(&key) else { return };
        *used = turn;
        unsafe { self.context.DrawTextLayout(Vector2 { x: r.x, y: r.y }, &*layout, &self.brush, D2D1_DRAW_TEXT_OPTIONS_CLIP) }
    }

    fn words(&mut self, text: &str, bold: u32, r: Rect, color: Color) {
        let Some(layout) = self.lines(text, bold, r.w).cloned() else { return };
        self.ink(color);
        unsafe { self.context.DrawTextLayout(Vector2 { x: r.x, y: r.y }, &layout, &self.brush, D2D1_DRAW_TEXT_OPTIONS_NONE) }
    }

    fn tall(&mut self, text: &str, bold: u32, width: f32) -> f32 {
        let mut about = DWRITE_TEXT_METRICS::default();
        match self.lines(text, bold, width) {
            Some(layout) if unsafe { layout.GetMetrics(&mut about) }.is_ok() => about.height.ceil(),
            _ => 16.,
        }
    }

    fn icon(&mut self, app: &App, r: Rect, alpha: f32) {
        let Some(icon) = &app.icon else { return };
        let same = std::sync::Arc::as_ptr(icon) as usize;
        if self.icons.get(&app.key).is_none_or(|(of, _)| *of != same) {
            let made = unsafe {
                self.context.CreateBitmap(
                    D2D_SIZE_U { width: icon.width, height: icon.height },
                    Some(icon.pixels.as_ptr() as _),
                    icon.width * 4,
                    &D2D1_BITMAP_PROPERTIES1 { pixelFormat: premultiplied(), dpiX: 96., dpiY: 96., ..Default::default() },
                )
            };
            let Ok(bitmap) = made else { return };
            self.icons.insert(app.key.clone(), (same, bitmap));
        }
        let bitmap = &self.icons[&app.key].1;
        unsafe {
            self.context.DrawBitmap(
                bitmap,
                Some(&sides(r)),
                alpha * self.veil,
                D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
                None,
                None,
            );
        }
    }

    fn clip(&mut self, r: Rect, radius: f32) {
        unsafe {
            let shape = (radius > 0.).then(|| self.factory.CreateRoundedRectangleGeometry(&round(r, radius)).ok()).flatten();
            self.clips.push(shape.is_some());
            match shape {
                Some(shape) => {
                    let mut layer = D2D1_LAYER_PARAMETERS1 {
                        contentBounds: sides(r),
                        geometricMask: std::mem::ManuallyDrop::new(shape.cast().ok()),
                        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        maskTransform: Matrix3x2::identity(),
                        opacity: 1.,
                        ..Default::default()
                    };
                    self.context.PushLayer(&layer, None);
                    std::mem::ManuallyDrop::drop(&mut layer.geometricMask);
                }
                None => self.context.PushAxisAlignedClip(&sides(r), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE),
            }
        }
    }

    fn unclip(&mut self) {
        unsafe {
            match self.clips.pop() {
                Some(true) => self.context.PopLayer(),
                Some(false) => self.context.PopAxisAlignedClip(),
                None => {}
            }
        }
    }
}

/// Also says whether it is the processor that draws.
fn device() -> Result<(ID3D11Device, bool)> {
    let mut last = Error::from(E_FAIL);
    // Without a working graphics driver, Windows can still draw with the processor.
    // A copy that is being worked on can try that with SWELL_WEAK.
    let weak = cfg!(debug_assertions) && std::env::var_os("SWELL_WEAK").is_some();
    for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP].into_iter().skip(weak as usize) {
        let mut device = None;
        let made = unsafe {
            D3D11CreateDevice(
                None,
                kind,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
        };
        match (made, device) {
            (Ok(()), Some(device)) => return Ok((device, kind == D3D_DRIVER_TYPE_WARP)),
            (Err(error), _) => last = error,
            _ => {}
        }
    }
    Err(last)
}

fn premultiplied() -> D2D1_PIXEL_FORMAT {
    D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }
}

fn sides(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }
}

fn round(r: Rect, radius: f32) -> D2D1_ROUNDED_RECT {
    let radius = radius.min(r.w / 2.).min(r.h / 2.);
    D2D1_ROUNDED_RECT { rect: sides(r), radiusX: radius, radiusY: radius }
}

/// The first of these fonts that this Windows has.
fn pick(write: &IDWriteFactory, names: &[&str]) -> Result<HSTRING> {
    unsafe {
        let mut all = None;
        write.GetSystemFontCollection(&mut all, false)?;
        let all = all.ok_or(E_FAIL)?;
        for name in names {
            let (mut index, mut has) = (0, BOOL(0));
            all.FindFamilyName(&HSTRING::from(*name), &mut index, &mut has)?;
            if has.as_bool() {
                return Ok(HSTRING::from(*name));
            }
        }
    }
    Ok(HSTRING::from(names[names.len() - 1]))
}

fn format(write: &IDWriteFactory, font: Font, align: Align, words: &HSTRING, glyphs: &HSTRING) -> Result<IDWriteTextFormat> {
    let (family, weight, size) = match font {
        Font::Title => (words, DWRITE_FONT_WEIGHT_SEMI_BOLD, 13.),
        Font::Body => (words, DWRITE_FONT_WEIGHT_SEMI_BOLD, 13.),
        Font::Small => (words, DWRITE_FONT_WEIGHT_NORMAL, 12.),
        Font::Glyph => (glyphs, DWRITE_FONT_WEIGHT_NORMAL, 17.),
        Font::GlyphSmall => (glyphs, DWRITE_FONT_WEIGHT_NORMAL, 12.),
    };
    unsafe {
        let format =
            write.CreateTextFormat(family, None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!(""))?;
        format.SetTextAlignment(match align {
            Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
            Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
            Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
        })?;
        format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        let dots = write.CreateEllipsisTrimmingSign(&format)?;
        format
            .SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &dots)?;
        Ok(format)
    }
}
