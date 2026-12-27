//! The Android theme format uses ARGB colors and sizes in tenths.
use super::*;
use panko::Color;
use std::fmt::Write;
use std::ops::{Index, IndexMut};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Solid,
    Color,
    Size(u32),
    Switch,
}

macro_rules! parts {
    ($($part:ident, $key:literal, $kind:expr, $default:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum Part { $($part,)* }
        pub(crate) const PARTS: &[Part] = &[$(Part::$part,)*];
        impl Part {
            pub(crate) fn key(self) -> &'static str {match self {$(Self::$part => $key,)*}}
            pub(crate) fn kind(self) -> Kind {match self {$(Self::$part => $kind,)*}}
        }
        const DEFAULTS: [u32; PARTS.len()] = [$($default,)*];
    }
}

parts! {
    Background, "background", Kind::Solid, 0xff202124;
    Floor, "background-bottom", Kind::Solid, 0xff202124;
    Stripe, "stripe", Kind::Color, 0;
    Cloth, "cloth", Kind::Size(200), 0;
    Key, "key", Kind::Color, 0xff3c4043;
    KeyBottom, "key-bottom", Kind::Color, 0xff3c4043;
    Special, "other-key", Kind::Color, 0xff2d2f33;
    SpecialBottom, "other-key-bottom", Kind::Color, 0xff2d2f33;
    Pressed, "pressed", Kind::Color, 0xff7da7f0;
    Slide, "outline-slide", Kind::Color, 0;
    Peck, "outline-peck", Kind::Color, 0x70e8eaed;
    Corner, "corner", Kind::Size(400), 65;
    Gap, "gap", Kind::Size(80), 22;
    Shine, "shine", Kind::Size(1000), 0;
    Shadow, "shadow", Kind::Size(1000), 0;
    Bare, "bare-bottom-row", Kind::Switch, 0;
    Letters, "letters", Kind::Color, 0xffe8eaed;
    Hints, "hints", Kind::Color, 0x80e8eaed;
    Text, "text", Kind::Color, 0xffe8eaed;
    Accent, "accent", Kind::Color, 0xff7da7f0;
    Choice, "choice", Kind::Color, 0xff5f6368;
    Rainbow, "rainbow", Kind::Switch, 0;
    Touch, "touch", Kind::Color, 0xff7da7f0;
    Disc, "disc", Kind::Color, 0xff202124;
    Light, "light", Kind::Color, 0xff7da7f0;
    Curve1, "curve-1", Kind::Color, 0xfff0502a;
    Curve2, "curve-2", Kind::Color, 0xff7cb800;
    Curve3, "curve-3", Kind::Color, 0xff0aa0ea;
    Curve4, "curve-4", Kind::Color, 0xfffbb30c;
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub(crate) struct Skin {
    pub(crate) name: String,
    values: [u32; PARTS.len()],
}
impl Index<Part> for Skin {
    type Output = u32;
    fn index(&self, part: Part) -> &u32 {
        &self.values[part as usize]
    }
}
impl IndexMut<Part> for Skin {
    fn index_mut(&mut self, part: Part) -> &mut u32 {
        &mut self.values[part as usize]
    }
}

pub(crate) fn argb(value: u32) -> Color {
    let [a, r, g, b] = value.to_be_bytes();
    Color::from_rgba8(r, g, b, a)
}

fn clean(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(40)
        .collect::<String>()
        .trim()
        .to_owned()
}

impl Skin {
    fn new(name: &str) -> Self {
        Self {
            name: clean(name),
            values: DEFAULTS,
        }
    }
    pub(crate) fn color(&self, part: Part) -> Color {
        argb(self[part])
    }
    pub(crate) fn value(&self, part: Part) -> String {
        let v = self[part];
        match part.kind() {
            Kind::Size(_) => (v as f32 / 10.).to_string(),
            Kind::Switch => if v == 0 { "off" } else { "on" }.into(),
            _ if v >> 24 == 255 => format!("#{:06x}", v & 0xffffff),
            _ => format!("#{v:08x}"),
        }
    }
    pub(crate) fn write(&self) -> String {
        let mut out = format!("NoorType theme\nname: {}\n", clean(&self.name));
        for &part in PARTS {
            let _ = writeln!(out, "{}: {}", part.key(), self.value(part));
        }
        out
    }
    pub(crate) fn read(input: &str) -> Option<Self> {
        let mut s = Self::new("My theme");
        let (_, text) = input.split_once("NoorType theme")?;
        for line in text.lines() {
            let Some((key, v)) = line.split_once(':') else {
                continue;
            };
            let v = v.trim();
            if key.trim() == "name" {
                s.name = clean(v);
                continue;
            }
            let Some(&part) = PARTS.iter().find(|p| p.key() == key.trim()) else {
                continue;
            };
            s[part] = match part.kind() {
                Kind::Size(max) => match v.parse::<f32>() {
                    Ok(n) if n.is_finite() => ((n * 10.).round() as u32).min(max),
                    _ => continue,
                },
                Kind::Switch => u32::from(v == "on"),
                kind => {
                    let digits = v.trim_start_matches('#');
                    if !matches!(digits.len(), 6 | 8) {
                        continue;
                    }
                    let Ok(rgb) = u32::from_str_radix(digits, 16) else {
                        continue;
                    };
                    if kind == Kind::Solid || digits.len() == 6 {
                        rgb | 0xff000000
                    } else {
                        rgb
                    }
                }
            }
        }
        Some(s)
    }

    pub(crate) fn preset(name: &str, light: bool, rainbow: bool, accent: u32) -> Self {
        use Part::*;
        let mut s = Self::new(name);
        let black = rainbow || name == "Black";
        let classic = name == "Classic";
        let (background, key, side, ink) = if black {
            (
                0xff000000,
                if rainbow { 0xff070707 } else { 0xff141414 },
                0,
                0xffffffff,
            )
        } else if light {
            (0xffdfe8eb, 0xffffffff, 0xffcfd3da, 0xff122839)
        } else {
            (0xff10151f, 0xff334052, 0xff222d3e, 0xfff5f8ff)
        };
        s[Background] = background;
        s[Floor] = background;
        s[Key] = key;
        s[KeyBottom] = if black || light { key } else { 0xff2d3849 };
        s[Special] = side;
        s[SpecialBottom] = side;
        s[Letters] = ink;
        s[Text] = ink;
        s[Hints] = ink & 0xffffff | 0xc4000000;
        s[Peck] = ink & 0xffffff | 0x70000000;
        s[Disc] = background;
        s[Rainbow] = rainbow as u32;
        s[Bare] = rainbow as u32;
        s[Choice] = if light { 0xffc9d7ee } else { 0xff5f6368 };
        for part in [Touch, Pressed, Light, Accent] {
            s[part] = accent;
        }
        if classic {
            s[Background] = if light { 0xffc0c5cd } else { 0xff332f2c };
            s[Floor] = if light { 0xffd3d5d9 } else { 0xff211f1b };
            s[Cloth] = if light { 50 } else { 90 };
            s[Key] = if light { 0x70ffffff } else { 0x10ffffff };
            s[KeyBottom] = if light { 0x40ffffff } else { 0x08ffffff };
            s[Special] = s[Key];
            s[SpecialBottom] = s[KeyBottom];
            s[Corner] = 80;
            s[Gap] = 30;
        }
        s
    }

    pub(crate) fn light(&self) -> bool {
        let c = self.color(Part::Background);
        c.r * 0.21 + c.g * 0.72 + c.b * 0.07 > 0.55
    }
    fn tint(&mut self, channel: usize, amount: f32) {
        for &p in PARTS {
            if !matches!(p.kind(), Kind::Color | Kind::Solid) {
                continue;
            }
            let [a, r, g, b] = self[p].to_be_bytes();
            let [mut h, mut s, mut v, _] = Color::<u8>::from([r, g, b, a]).to_hsva();
            match channel {
                0 => h = (h + amount * 360.).rem_euclid(360.),
                1 => s = (s * amount * 2.).min(1.),
                _ => v = (v * amount * 2.).min(1.),
            }
            let c = Color::<u8>::from_hsv(h, s, v);
            self[p] = u32::from_be_bytes([a, c.r, c.g, c.b]);
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum StyleAction {
    New,
    Choose(usize),
    Delete,
    Confirm,
    Duplicate,
    Rename,
    Import,
    Export,
    Night,
    Edit(Part),
    Channel(usize),
    Reset,
    Tint,
    Classic,
    Black,
    System,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Library {
    pub(crate) own: Vec<Skin>,
    pub(crate) day: Option<usize>,
    pub(crate) night: Option<usize>,
    pub(crate) system: bool,
    #[serde(skip)]
    pub(crate) dark: bool,
}

impl Settings {
    pub(crate) fn selected(&self) -> Option<usize> {
        let t = &self.themes;
        if t.dark { t.night.or(t.day) } else { t.day }
    }
    pub(crate) fn custom(&self) -> Option<&Skin> {
        self.themes.own.get(self.selected()?)
    }
    pub(crate) fn light(&self) -> bool {
        self.custom().map_or(
            if self.themes.system {
                !self.themes.dark
            } else {
                self.light
            },
            Skin::light,
        )
    }
    pub(crate) fn skin(&self) -> Skin {
        if let Some(s) = self.custom() {
            return s.clone();
        }
        let light = self.light();
        let accent = argb(0xff000000 | view::ACCENTS[self.accent]);
        let accent = if light {
            accent.lerp(argb(0xff001525), 0.46)
        } else {
            accent
        };
        let [r, g, b, a] = accent.to_rgba_u32().to_le_bytes();
        let mut s = Skin::preset(
            if self.rainbow {
                "Rainbow"
            } else if light {
                "Light"
            } else {
                "Dark"
            },
            light,
            self.rainbow,
            u32::from_be_bytes([a, r, g, b]),
        );
        s[Part::Corner] = [10, 115, 165, 260][self.radius];
        s[Part::Gap] = [5, 22, 30, 40][self.gap];
        s
    }
}

impl App {
    pub fn system_dark(&mut self, dark: bool) {
        self.settings.themes.dark = dark;
    }

    fn choose_skin(&mut self, id: Option<usize>) {
        let t = &mut self.settings.themes;
        if t.dark && t.night.is_some() {
            t.night = id;
        } else {
            t.day = id;
        }
        self.dirty = true;
    }

    fn free_name(&self, wanted: &str) -> String {
        let name = clean(wanted);
        let base = if name.is_empty() { "My theme" } else { &name };
        let mut out = base.to_owned();
        let mut i = 2;
        while self.settings.themes.own.iter().any(|t| t.name == out) {
            out = format!("{} {i}", base.chars().take(32).collect::<String>());
            i += 1;
        }
        out
    }

    pub(crate) fn add_skin(&mut self, mut skin: Skin) {
        skin.name = self.free_name(&skin.name);
        let i = self.settings.themes.own.len();
        self.settings.themes.own.push(skin);
        self.choose_skin(Some(i));
        self.open(Page::Design);
    }

    pub(crate) fn name_done(&mut self) {
        let name = clean(&self.query);
        if !name.is_empty()
            && let Some(i) = self.settings.selected()
            && self.settings.themes.own[i].name != name
        {
            self.settings.themes.own[i].name = self.free_name(&name);
            self.dirty = true;
        }
        self.query.clear();
        self.open(Page::Design);
    }

    pub(crate) fn style(&mut self, action: StyleAction) {
        use StyleAction::*;
        let selected = self.settings.selected();
        match action {
            New | Duplicate => {
                let mut s = self.settings.skin();
                if action == New {
                    s.name = "My theme".into();
                }
                self.add_skin(s);
            }
            Classic | Black => {
                let name = if action == Classic {
                    "Classic"
                } else {
                    "Black"
                };
                let s = Skin::preset(
                    name,
                    self.settings.light(),
                    false,
                    self.settings.skin()[Part::Accent],
                );
                if let Some(i) = self.settings.themes.own.iter().position(|t| *t == s) {
                    self.choose_skin(Some(i));
                } else {
                    self.add_skin(s);
                }
                self.open(Page::Theme);
            }
            System => {
                self.settings.themes.day = None;
                self.settings.themes.night = None;
                self.settings.themes.system = true;
                self.settings.rainbow = false;
                self.dirty = true;
            }
            Choose(i) if i < self.settings.themes.own.len() => {
                self.choose_skin(Some(i));
                self.open(Page::Design);
            }
            Import | Export if !self.secure && self.normal.is_none() => {
                self.file = Some(Transfer {
                    kind: Document::Theme,
                    export: action == Export,
                });
            }
            Night => {
                let t = &mut self.settings.themes;
                t.night = if selected == t.night { None } else { selected };
                self.dirty = true;
                self.open(Page::Theme);
            }
            Rename => {
                self.open(Page::Letters);
                self.set_search(true);
                self.naming = true;
                self.query.clear();
            }
            Delete => self.open(Page::RemoveTheme),
            Confirm => {
                if let Some(i) = selected {
                    let t = &mut self.settings.themes;
                    t.own.remove(i);
                    for id in [&mut t.day, &mut t.night] {
                        *id = id.filter(|&n| n != i).map(|n| n - usize::from(n > i));
                    }
                    self.dirty = true;
                }
                self.open(Page::Theme);
            }
            Edit(part) => {
                self.edit_part = part;
                self.original = self.settings.custom().cloned();
                self.open(Page::Color);
            }
            Tint => {
                self.original = self.settings.custom().cloned();
                self.tint = [0.5; 3];
                self.open(Page::Tint);
            }
            Reset => {
                if let (Some(i), Some(old)) = (selected, &self.original) {
                    self.settings.themes.own[i] = old.clone();
                    self.tint = [0.5; 3];
                    self.dirty = true;
                }
            }
            _ => (),
        }
    }

    pub(crate) fn channel(&mut self, index: usize, x: f32) {
        let Some(i) = self.settings.selected() else {
            return;
        };
        let s = &mut self.settings.themes.own[i];
        let t = ((x - 100.) / 410.).clamp(0., 1.);
        if self.page == Page::Tint && index < 3 {
            self.tint[index] = t;
            if let Some(original) = &self.original {
                *s = original.clone();
                for (n, &v) in self.tint.iter().enumerate() {
                    if v != 0.5 {
                        s.tint(n, v);
                    }
                }
            }
        } else if self.page == Page::Color {
            let p = self.edit_part;
            s[p] = match p.kind() {
                Kind::Switch => u32::from(t >= 0.5),
                Kind::Size(max) => (t * max as f32).round() as u32,
                _ => {
                    let mut bytes = s[p].to_be_bytes();
                    bytes[(index + 1) % 4] = (255. * t).round() as u8;
                    if p.kind() == Kind::Solid {
                        bytes[0] = 255;
                    }
                    u32::from_be_bytes(bytes)
                }
            };
        }
        self.dirty = true;
    }
}
