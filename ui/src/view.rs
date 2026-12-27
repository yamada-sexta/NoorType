use super::*;
use noortype_engine::keys::KeyShape;
use nori::{
    adaptive::{Item, row, stack},
    input::{Role, Target},
};
use nori_theme::{ButtonInput, ButtonState, ButtonStyle, Radius, ResolvedTheme, Style, Theme};
use panko::Color;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Serialize)]
pub enum Draw {
    Mesh(f32, f32, f32, f32, f32, u32, u32, Vec<[f32; 2]>),
    Gradient(f32, f32, f32, f32, f32, u32, u32),
    Box(f32, f32, f32, f32, f32, u32),
    Text(f32, f32, f32, f32, String, u32),
    Icon(f32, f32, f32, f32, char, u32),
    Line(f32, f32, f32, f32, f32, u32),
}

fn rgb(c: u32) -> Color {
    Color::from_rgb8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_xywh(x, y, w, h)
}
#[path = "view_icons.rs"]
mod controls;
#[path = "view_theme.rs"]
mod editor;
#[path = "icons.rs"]
mod icons;
#[path = "motion.rs"]
mod motion;
#[path = "view_resize.rs"]
mod placement;

pub(crate) const ACCENTS: [u32; 5] = [0x57dfc2, 0x79baff, 0xc3a1ff, 0xff8ea8, 0xffbd6a];
struct View {
    theme: ResolvedTheme,
    accent: Color,
    bg: Color,
    skin: Option<Skin>,
    key: Color,
    side: Color,
    fg: Color,
    muted: Color,
    draw: Vec<Draw>,
    animating: bool,
    count: usize,
}

impl View {
    fn new(s: &Settings) -> Self {
        // Resolving all Material roles on every touch is costly on mobile.
        static THEMES: std::sync::LazyLock<[ResolvedTheme; 2]> = std::sync::LazyLock::new(|| {
            [true, false].map(|dark| ResolvedTheme::new(Style::MaterialExpressive, dark))
        });
        let theme = THEMES[usize::from(s.light())];
        let palette = theme.palette();
        let bg = rgb(if s.rainbow {
            0
        } else if s.light {
            0xdfe8eb
        } else {
            0x111822
        });
        let fg = if s.light {
            rgb(0x122839)
        } else {
            rgb(0xf0f6ff)
        };
        let accent = rgb(ACCENTS[s.accent]);
        Self {
            theme,
            skin: None,
            bg,
            fg,
            accent: if s.light {
                accent.lerp(rgb(0x001525), 0.46)
            } else {
                accent
            },
            key: if s.rainbow {
                rgb(0x0a0a0b)
            } else if s.light {
                rgb(0xffffff)
            } else {
                rgb(0x293443)
            },
            side: bg.lerp(palette.foreground, 0.085),
            muted: fg.lerp(bg, 0.32),
            draw: vec![],
            animating: false,
            count: 0,
        }
    }

    fn apply(&mut self, s: &Skin) {
        self.bg = s.color(Part::Background);
        self.fg = s.color(Part::Text);
        self.muted = s.color(Part::Hints);
        self.key = s.color(Part::Key);
        self.side = s.color(Part::Special);
        self.accent = s.color(Part::Accent);
        self.skin = Some(s.clone());
    }

    fn gradient(&mut self, r: Rect, radius: f32, a: Color, b: Color) {
        if a == b {
            self.fill(r, radius, a);
        } else {
            self.draw.push(Draw::Gradient(
                r.left(),
                r.top(),
                r.width(),
                r.height(),
                radius,
                a.to_rgba_u32(),
                b.to_rgba_u32(),
            ));
        }
    }

    fn background(&mut self, r: Rect, s: &Skin) {
        self.gradient(r, 0., s.color(Part::Background), s.color(Part::Floor));
        let cloth = s[Part::Cloth] as f32 / 1000.;
        if cloth > 0. {
            for i in (0..r.width() as usize).step_by(4) {
                let x = r.left() + i as f32;
                self.line(
                    Vec2::new(x, r.top()),
                    Vec2::new(x, r.bottom()),
                    0.8,
                    rgb(0xffffff).alpha_multiply(cloth),
                );
            }
            for i in (0..r.height() as usize).step_by(3) {
                let y = r.top() + i as f32;
                self.line(
                    Vec2::new(r.left(), y),
                    Vec2::new(r.right(), y),
                    0.9,
                    rgb(0).alpha_multiply(cloth),
                );
            }
        }
        if s[Part::Stripe] != 0 {
            for i in 0..3 {
                self.fill(
                    rect(
                        r.left(),
                        r.top() + i as f32 * r.height() * 0.4,
                        r.width(),
                        r.height() * 0.2,
                    ),
                    0.,
                    s.color(Part::Stripe),
                );
            }
        }
    }

    fn fill(&mut self, r: Rect, radius: f32, color: Color) {
        self.draw.push(Draw::Box(
            r.min.x,
            r.min.y,
            r.width(),
            r.height(),
            radius,
            color.to_rgba_u32(),
        ));
    }
    fn text(&mut self, r: Rect, label: &str, size: f32, color: Color) {
        let p = r.center();
        let fit = r.width() / (label.graphemes(true).count().max(1) as f32 * 0.57);
        self.draw.push(Draw::Text(
            p.x,
            p.y,
            size.min(fit.max(11.)),
            r.width(),
            label.to_owned(),
            color.to_rgba_u32(),
        ));
    }
    fn line(&mut self, a: Vec2, b: Vec2, width: f32, color: Color) {
        self.draw
            .push(Draw::Line(a.x, a.y, b.x, b.y, width, color.to_rgba_u32()));
    }

    fn target(&mut self, app: &mut App, key: Action, r: Rect, label: &str) {
        app.targets.push(Target {
            bounds: r,
            hover_bounds: r,
            role: Role::Button,
            label: label.into(),
            action: key,
            tooltip: None,
            menu: None,
            progress: None,
            reveal_y: 0.,
            group: None,
            tab_stop: true,
            toggle: false,
            selected: false,
            disabled: false,
            on_middle: None,
            on_activate: None,
            dropdown: None,
            slider: None,
            value: None,
        });
    }

    fn button(
        &mut self,
        app: &mut App,
        key: Action,
        r: Rect,
        label: &str,
        size: f32,
        selected: bool,
    ) {
        use Action::*;
        self.target(app, key, r, label);
        let s = &app.settings;
        let pressed = app.fingers.values().any(|f| {
            if matches!(key, Letter(_)) {
                r.contains(f.point)
            } else {
                f.key == key
            }
        });
        let state = ButtonState {
            pressed,
            selected,
            ..Default::default()
        };
        let visual = self.theme.button_visual(ButtonInput {
            style: if selected {
                ButtonStyle::PRIMARY
            } else {
                ButtonStyle::SURFACE
            },
            state,
            radius: Radius::Fixed(
                self.skin
                    .as_ref()
                    .map_or([1., 11.5, 16.5, 26.][s.radius], |skin| {
                        skin[Part::Corner] as f32 / 10.
                    }),
            ),
        });
        if app.buttons.len() <= self.count {
            app.buttons.push(Button::default());
        }
        let gap = self
            .skin
            .as_ref()
            .map_or([0.5, 2.2, 3., 4.][s.gap], |skin| {
                skin[Part::Gap] as f32 / 10.
            })
            .min(r.height() * 0.35)
            .min(r.width() * 0.35);
        let button = &mut app.buttons[self.count];
        self.count += 1;
        let face = button.draw(r.expand(-gap), &visual, state);
        self.animating |= face.animating;
        let mut bounds = face.bounds;
        let face_radius = if self.skin.is_some()
            && matches!(key, Open(Page::Menu) | Peck | Enter)
            && s.custom().is_none()
            && s.radius == 1
        {
            bounds.height() * 0.5
        } else {
            face.radius
        };
        let mut fill = if selected {
            self.accent
        } else if matches!(key, Letter(_) | Type(_) | Emoji(_)) {
            self.key
        } else {
            self.side
        };
        let skin = self.skin.as_ref();
        let normal = matches!(key, Letter(_) | Type(_) | Emoji(_));
        let mut bottom = if selected {
            fill
        } else {
            skin.map_or(fill, |s| {
                s.color(if normal {
                    Part::KeyBottom
                } else {
                    Part::SpecialBottom
                })
            })
        };
        if key == Shift && selected && s.custom().is_none() && !s.rainbow {
            fill = self.fg.lerp(self.accent, 0.23);
            bottom = fill;
        }
        if pressed {
            fill = skin.map_or(fill.lerp(self.accent, 0.55), |s| s.color(Part::Pressed));
            bottom = fill;
        }
        if s.motion && matches!(key, Letter(_)) {
            for f in app.fingers.values() {
                let d = f.point - r.center();
                let amount = (1. - d.length() / 99.).max(0.);
                bounds = bounds.translated(d * (s.prefs.jiggle as f32 * 0.04 * amount));
                let sink = amount * s.prefs.sink as f32 * 0.0015;
                bounds = bounds.expand(-bounds.height().min(bounds.width()) * sink);
                let lit = if skin.is_some_and(|s| s[Part::Rainbow] != 0) {
                    Self::shimmer(app.now, r.left() + r.top())
                } else {
                    skin.map_or(self.accent, |s| s.color(Part::Light))
                };
                fill = fill.lerp(lit, amount * (s.prefs.light as f32 / 270.));
                bottom = bottom.lerp(lit, amount * (s.prefs.light as f32 / 270.));
            }
        }
        let bare = skin.is_some_and(|s| s[Part::Bare] != 0)
            && r.bottom() >= app.settings.bottom() - 0.01
            && !pressed;
        let edge = skin.map_or(
            if app.peck {
                self.fg
            } else {
                Color::TRANSPARENT
            },
            |s| s.color(if app.peck { Part::Peck } else { Part::Slide }),
        );
        let ink = if selected {
            self.bg
        } else if normal {
            skin.map_or(self.fg, |s| s.color(Part::Letters))
        } else {
            self.fg
        };
        let shine = skin.map_or(0., |s| s[Part::Shine] as f32 / 1000.);
        let shadow = skin.map_or(0., |s| s[Part::Shadow] as f32 / 1000.);
        if !bare && (skin.is_none() || s.prefs.borders || selected || pressed) {
            if shadow > 0. {
                self.fill(
                    bounds.translated(Vec2::new(0., 1.5)),
                    face_radius,
                    rgb(0).alpha_multiply(shadow),
                );
            }
            if !edge.is_transparent() && app.page == Page::Letters {
                self.surface(app, bounds, face_radius, edge, edge);
                bounds = bounds.expand(-1.);
            }
            if shine > 0. {
                fill = fill.lerp(rgb(0xffffff), shine * 0.6);
            }
            self.surface(app, bounds, face_radius, fill, bottom);
        }
        let bounds =
            if matches!(key, Letter(c) if "qwertyuiop".contains(c)) && s.prefs.hints && !s.digits {
                bounds.translated(Vec2::new(0., 2.2))
            } else {
                bounds
            };
        self.caption(app, key, bounds, label, size, ink);
    }

    fn grid(
        &mut self,
        app: &mut App,
        area: Rect,
        cols: usize,
        rows: usize,
        items: Vec<(Action, String, bool)>,
    ) {
        let slots = stack(
            area,
            0.,
            &vec![Item::stretch(Vec2::new(area.width(), 0.)); rows],
        );
        let w = area.width() / cols as f32;
        for (i, (key, label, on)) in items.into_iter().enumerate().take(rows * cols) {
            let y = slots[i / cols];
            self.button(
                app,
                key,
                rect(area.left() + (i % cols) as f32 * w, y.top(), w, y.height()),
                &label,
                if matches!(key, Action::Emoji(_)) {
                    29.
                } else {
                    18.
                },
                on,
            );
        }
    }

    fn bar(&mut self, app: &mut App, area: Rect) {
        let open = !app.current.is_empty();
        let count = if app.settings.compact { 1 } else { 3 };
        if app.search {
            self.button(
                app,
                Action::Enter,
                area,
                &format!(
                    "{}   {}",
                    if app.naming {
                        "Theme name"
                    } else {
                        "Find emoji"
                    },
                    app.query
                ),
                19.,
                false,
            );
            return;
        }
        if !open && app.history.is_empty() && !app.settings.compact {
            self.tools(app, area);
            return;
        }
        if !app.settings.flow && !app.settings.compact {
            self.alternatives(app, area);
            return;
        }
        let words: Vec<_> = std::iter::once(&app.current)
            .filter(|_| open)
            .chain(app.history.iter().map(|w| &w.options))
            .filter(|words| !words.is_empty())
            .take(count)
            .cloned()
            .collect();
        if words.is_empty() {
            if app.settings.compact {
                self.button(app, Action::Space, area, "space", 17., false);
            }
            return;
        }
        let w = area.width() / words.len() as f32;
        for (i, word) in words.iter().enumerate() {
            let x = area.right() - w * (i + 1) as f32;
            let r = rect(x, area.top(), w, area.height());
            let key = Action::Bar(i);
            self.target(app, key, r, &word[0]);
            self.text(r, &word[0], 20., if i == 0 { self.accent } else { self.fg });
            for (j, d) in [(1, -1.), (2, 1.)] {
                if let Some(other) = word.get(j) {
                    self.text(
                        r.translated(Vec2::new(0., d * r.height() * 0.34)),
                        other,
                        12.,
                        self.muted,
                    );
                }
            }
        }
    }

    fn alternatives(&mut self, app: &mut App, area: Rect) {
        let open = !app.current.is_empty();
        let list = app.settings.prefs.list;
        let mut choices: Vec<_> = if open {
            app.current.iter()
        } else {
            app.history.first().map_or([].iter(), |w| w.options.iter())
        }
        .take(if list { 5 } else { 3 })
        .enumerate()
        .map(|(i, text)| {
            (
                if !open && i == 0 {
                    Action::Bar(0)
                } else {
                    Action::Slot(i)
                },
                text.clone(),
                i == 0,
            )
        })
        .collect();
        if !open && app.settings.prefs.phrases && (list || choices.is_empty()) {
            choices.extend(
                app.kb
                    .composer
                    .next_phrases()
                    .into_iter()
                    .take(3)
                    .enumerate()
                    .map(|(i, p)| (Action::Phrase(i), format!("{} …", p.words.join(" ")), true)),
            );
        }
        if !list && choices.len() > 1 {
            choices.swap(0, 1);
        }
        let rows = if list && choices.len() > 4 { 2 } else { 1 };
        let cols = choices.len().div_ceil(rows).max(1);
        let w = area.width() / cols as f32;
        let h = area.height() / rows as f32;
        for (i, (key, text, strong)) in choices.into_iter().enumerate() {
            let r = rect(
                area.left() + w * (i % cols) as f32,
                area.top() + h * (i / cols) as f32,
                w,
                h,
            );
            self.target(app, key, r, &text);
            self.text(
                r,
                &text,
                if rows == 1 { 20. } else { 16. },
                if strong { self.accent } else { self.fg },
            );
        }
    }

    fn tune(&mut self, app: &mut App) {
        use Slider::*;
        self.button(
            app,
            Action::Open(Page::Settings),
            rect(2., 2., 67., 46.),
            "Back",
            24.,
            false,
        );
        self.text(rect(75., 2., 385., 46.), "Timing and motion", 20., self.fg);
        self.button(
            app,
            Action::Open(Page::Letters),
            rect(471., 2., 67., 46.),
            "ABC",
            17.,
            true,
        );
        for (i, slider) in [Pause, Hold, Jiggle, Light, Sink].into_iter().enumerate() {
            let (name, value, low, high, _) = slider.labels(&app.settings);
            let y = 52. + i as f32 * 43.;
            self.target(app, Action::Tune(slider), rect(1., y, 538., 43.), name);
            let unit = match slider {
                Pause | Hold => " ms",
                Jiggle => "",
                _ => "%",
            };
            self.text(
                rect(3., y, 144., 43.),
                &format!("{name}  {value}{unit}"),
                16.,
                self.fg,
            );
            let w = 352. * (value as f32 - low as f32) / (high - low) as f32;
            self.fill(rect(160., y + 18., 352., 7.), 3., self.side);
            if w > 0. {
                self.fill(rect(160., y + 18., w, 7.), 3., self.accent);
            }
            self.fill(rect(150. + w, y + 11., 20., 20.), 10., self.fg);
        }
    }

    fn keys(&mut self, app: &mut App) {
        use Action::*;
        let compact = app.settings.compact && app.page == Page::Letters && !app.search;
        if !compact {
            let bar_h = app.settings.bar_height();
            let [menu, bar, mode] = row(
                rect(0., 0., WIDTH, bar_h),
                0.,
                [
                    Item::fixed(Vec2::new(58., bar_h)),
                    Item::stretch(Vec2::new(0., bar_h)),
                    Item::fixed(Vec2::new(88., bar_h)),
                ],
            );
            if !app.secure {
                self.button(
                    app,
                    Open(Page::Menu),
                    menu,
                    if app.normal.is_some() {
                        "Private menu"
                    } else {
                        "Menu"
                    },
                    23.,
                    app.normal.is_some(),
                );
                self.bar(app, bar);
                self.button(
                    app,
                    Peck,
                    mode,
                    if app.peck { "Peck" } else { "Slide" },
                    16.,
                    app.peck,
                );
            }
        }
        let upper = app.shift() != noortype_engine::text::Shift::None;
        let keys = if app.page == Page::Letters {
            app.bounds.clone()
        } else {
            layout(&app.settings, app.page, false)
        };
        for (key, r) in keys {
            let r = app.projected(r);
            let key = if app.secure && key == Open(Page::Emoji) {
                Type('@')
            } else {
                key
            };
            let label = match key {
                Letter(c) => if upper { c.to_ascii_uppercase() } else { c }.to_string(),
                Type(c) => c.to_string(),
                Shift => if app.shift() == noortype_engine::text::Shift::Lock {
                    "Caps lock"
                } else {
                    "Shift"
                }
                .into(),
                Space if compact => {
                    self.bar(app, r);
                    continue;
                }
                Space if app.settings.speed => format!("{} wpm", app.times.len()),
                Space => if app.normal.is_some() {
                    "Private"
                } else {
                    "space"
                }
                .into(),
                Erase => "Backspace".into(),
                Enter => "Enter".into(),
                Peck => if app.peck { "Peck" } else { "Slide" }.into(),
                Open(Page::Letters) => "ABC".into(),
                Open(Page::More) => "#+=".into(),
                Open(Page::Emoji) => "Emoji".into(),
                Open(Page::Numbers) => "789".into(),
                _ => "123".into(),
            };
            let size: f32 = if matches!(
                key,
                Letter(_) | Type(_) | Shift | Erase | Enter | Open(Page::Emoji)
            ) {
                26.
            } else {
                16.
            };
            self.button(
                app,
                key,
                r,
                &label,
                size.min(r.height() * 0.54).min(r.width() * 0.65),
                key == Enter || (key == Shift && upper) || (key == Peck && app.peck),
            );
            if let Letter(c) = key
                && app.settings.prefs.hints
                && !app.settings.digits
                && let Some(index) = "qwertyuiop".find(c)
            {
                self.text(
                    rect(r.right() - 18.5, r.top() + 5., 14., 14.),
                    &((index + 1) % 10).to_string(),
                    (r.height() * 0.24).min(12.5),
                    self.muted,
                );
            }
        }
        self.effects(app);
        self.quick(app);
        for (i, (a, b)) in app.kb.choice_bounds().enumerate() {
            if let Some(c) = app.choices.get(i) {
                let r = app.projected(rect(a.x, a.y, b.x - a.x, b.y - a.y));
                let chosen = Some(i) == app.choice;
                self.fill(
                    r,
                    6.,
                    if chosen {
                        self.accent
                    } else {
                        self.skin
                            .as_ref()
                            .map_or(self.side, |s| s.color(Part::Choice))
                    },
                );
                self.text(
                    r,
                    &c.to_string(),
                    24.,
                    if chosen { self.bg } else { self.fg },
                );
            }
        }
    }
}

fn layout(s: &Settings, page: Page, search: bool) -> Vec<(Action, Rect)> {
    use Action::*;
    let mut keys = vec![];
    let letters = page == Page::Letters;
    let rows = 4 + usize::from(s.digits && letters);
    let top = if letters && s.compact && !search {
        0.
    } else {
        s.bar_height()
    };
    let h = (s.bottom() - top) / rows as f32;
    let gap = if s.shape() == 1 && page != Page::Numbers {
        s.size().gap * WIDTH
    } else {
        0.
    };
    let one = s.shape() >= 2 && page != Page::Numbers;
    let unit = if one {
        s.size().hand * WIDTH / 10.
    } else {
        (WIDTH - gap) / 10.
    };
    let origin = if s.shape() == 3 && one {
        WIDTH - unit * 10.
    } else {
        0.
    };
    let mut add = |key, x: f32, y: i32, w: f32| {
        let start = origin + x * unit;
        let right = x + w * 0.5 > if letters && y == 2 { 6.5 } else { 5.3 };
        let across = x < 5. && x + w > 5. && w > 1.5;
        let shift = if right && !across { gap } else { 0. };
        keys.push((
            key,
            rect(
                start + shift,
                top + (y + rows as i32 - 4) as f32 * h,
                unit * w + if across { gap } else { 0. },
                h,
            ),
        ));
    };
    if page == Page::Numbers {
        for (i, c) in "789/456-123+0.=".chars().enumerate() {
            add(Type(c), (i % 4) as f32 * 2.5, (i / 4) as i32, 2.5);
        }
        add(Erase, 7.5, 3, 2.5);
        keys[12].0 = Open(Page::Letters);
        keys[14].0 = Type('0');
        keys[3].0 = Enter;
        return keys;
    }
    if letters {
        if s.digits {
            for (i, c) in "1234567890".chars().enumerate() {
                add(Type(c), i as f32, -1, 1.);
            }
        }
        for (i, c) in "qwertyuiop".chars().enumerate() {
            add(Letter(c), i as f32, 0, 1.);
        }
        let extra = 21. / 54.;
        for (i, c) in "asdfghjkl'".chars().enumerate() {
            add(
                Letter(c),
                i as f32 + extra,
                1,
                if i == 9 { 1. - extra } else { 1. },
            );
        }
        add(Shift, 0., 2, 1.5);
        for (i, c) in "zxcvbnm".chars().enumerate() {
            add(Letter(c), 1.5 + i as f32, 2, 1.);
        }
        add(Open(Page::Symbols), 0., 3, 1.5);
        add(if s.compact { Peck } else { Open(Page::Emoji) }, 1.5, 3, 1.);
        if !s.compact {
            add(Type(','), 2.5, 3, 1.);
        }
        add(
            Space,
            if s.compact { 2.5 } else { 3.5 },
            3,
            if s.compact {
                if s.prefs.period { 5. } else { 6. }
            } else {
                4.
            },
        );
        if !s.compact || s.prefs.period {
            add(Type('.'), 7.5, 3, 1.);
        }
    } else {
        let lines = if page == Page::Symbols {
            ["1234567890", "-/:;()$&@\""]
        } else {
            ["[]{}#%^*+=", "_\\|~<>£€¥•"]
        };
        for (y, line) in lines.iter().enumerate() {
            for (i, c) in line.chars().enumerate() {
                add(Type(c), i as f32, y as i32, 1.);
            }
        }
        add(
            Open(if page == Page::Symbols {
                Page::More
            } else {
                Page::Symbols
            }),
            0.,
            2,
            1.5,
        );
        for (i, c) in ".,?!'".chars().enumerate() {
            add(Type(c), 1.5 + i as f32 * 1.4, 2, 1.4);
        }
        add(Open(Page::Letters), 0., 3, 1.5);
        add(Open(Page::Numbers), 1.5, 3, 1.);
        add(Space, 2.5, 3, 6.);
    }
    add(Erase, 8.5, 2, 1.5);
    add(Enter, 8.5, 3, 1.5);
    if gap > 0. && letters {
        let b = keys.iter().find(|(k, _)| *k == Letter('b')).unwrap().1;
        keys.push((Letter('b'), b.translated(Vec2::new(gap, 0.))));
    }
    keys
}

impl App {
    pub(crate) fn geometry(&mut self) {
        self.bounds = layout(&self.settings, Page::Letters, self.search);
        let shapes: Vec<_> = self
            .bounds
            .iter()
            .map(|&(key, r)| KeyShape {
                letter: match key {
                    Action::Letter(c) => c,
                    Action::Space => ' ',
                    _ => '\0',
                },
                left: r.left(),
                right: r.right(),
                top: r.top(),
                bottom: r.bottom(),
            })
            .collect();
        self.kb.set_layout(&shapes, WIDTH);
    }

    pub(crate) fn paint(&mut self) -> (Vec<Draw>, bool) {
        let mut v = View::new(&self.settings);
        self.targets.begin();
        v.fill(rect(0., 0., WIDTH, HEIGHT), 0., v.bg);
        match self.page {
            Page::Letters | Page::Symbols | Page::More | Page::Numbers => {
                let skin = self.settings.skin();
                v.apply(&skin);
                v.background(rect(0., 0., WIDTH, HEIGHT), &skin);
                v.keys(self);
            }
            Page::Emoji => v.emoji_slide(self),
            Page::Tune => v.tune(self),
            Page::Resize => v.resize(self),
            Page::Color | Page::Tint => v.design(self),
            _ => v.panel(self),
        }
        self.targets.finish();
        (v.draw, v.animating)
    }
}

impl View {
    fn panel(&mut self, app: &mut App) {
        use Action::*;
        let area = rect(2., 54., 536., 214.);
        let mut items = vec![];
        let mut cols = 3;
        let mut rows = 3;
        let s = &app.settings;
        let mut add = |key, label: &str| items.push((key, label.to_string(), false));
        let title = match app.page {
            Page::Menu => {
                for (page, label) in [
                    (Page::Settings, "Settings"),
                    (Page::Theme, "Themes"),
                    (Page::Emoji, "Emoji"),
                    (Page::Edit, "Edit text"),
                    (Page::Words, "My words"),
                    (Page::Numbers, "Numbers"),
                ] {
                    if page != Page::Words || app.normal.is_none() {
                        add(Open(page), label);
                    }
                }
                add(Peck, if app.peck { "Slide mode" } else { "Peck mode" });
                if !app.private_field {
                    add(
                        Private,
                        if app.normal.is_some() {
                            "End private"
                        } else {
                            "Private mode"
                        },
                    );
                }
                add(Open(Page::Symbols), "Symbols");
                "NoorType™".into()
            }
            Page::Settings => {
                rows = 4;
                for (i, (name, on)) in [
                    ("Auto capitals", s.caps),
                    ("Auto space", s.space),
                    ("Pause", false),
                    ("Number row", s.digits),
                    ("Compact", s.compact),
                    ("Flicks", s.flicks),
                    ("Shape", false),
                    ("Motion", s.motion),
                    ("Speed", s.speed),
                    ("Height", false),
                    ("Flow bar", s.flow),
                    #[cfg(any(target_os = "android", target_arch = "wasm32"))]
                    ("Haptics", s.haptics),
                ]
                .into_iter()
                .enumerate()
                {
                    let label = match i {
                        0 if s.caps && s.prefs.field_caps => "Capitals  field".into(),
                        2 => format!("Pause  {} ms", s.pause_ms()),
                        10 => if s.flow {
                            "Bar  flow"
                        } else if s.prefs.list {
                            "Bar  list"
                        } else {
                            "Bar  slots"
                        }
                        .into(),
                        11 if s.haptics => format!(
                            "Haptics  {}",
                            ["system", "light", "strong"][s.prefs.strength]
                        ),
                        6 => ["Full", "Split", "Left hand", "Right hand"][s.shape()].into(),
                        9 => format!("Height  {:.0}%", app.height() * 100.),
                        _ => format!("{name}  {}", if on { "on" } else { "off" }),
                    };
                    items.push((Option(i), label, on));
                }
                items.push((Open(Page::Resize), "Resize".into(), false));
                items.push((Open(Page::Theme), "Themes".into(), false));
                items.push((Open(Page::Tune), "Timing & motion".into(), false));
                items.extend(s.choices());
                "Settings".into()
            }
            Page::Theme => {
                cols = 5;
                rows = 4;
                items = Self::themes(app);
                format!("Themes · {}", s.skin().name)
            }
            Page::Design => {
                cols = 4;
                rows = 4;
                items = Self::parts(app);
                s.skin().name
            }
            Page::RemoveTheme => {
                add(Style(StyleAction::Confirm), "Delete");
                add(Open(Page::Design), "Cancel");
                "Delete this theme?".into()
            }
            Page::Clips => {
                cols = 2;
                rows = 4;
                if app.normal.is_none() && s.prefs.clipboard {
                    for (i, text) in s.pinned.iter().chain(&app.clips).enumerate() {
                        add(
                            Clip(i),
                            &text
                                .replace(['\n', '\r'], " ")
                                .chars()
                                .take(27)
                                .collect::<String>(),
                        );
                        add(Pin(i), if i < s.pinned.len() { "Unpin" } else { "Pin" });
                    }
                }
                add(Edit(5), "Paste");
                add(ClearClips, "Clear recent");
                "Clipboard".into()
            }
            Page::Edit => {
                cols = 4;
                rows = 4;
                for (i, label) in [
                    (8, "Undo"),
                    (9, "Redo"),
                    (10, "Select all"),
                    (
                        11,
                        if app.editor.selecting {
                            "Selecting"
                        } else {
                            "Select"
                        },
                    ),
                    (6, "Home"),
                    (1, "Up"),
                    (7, "End"),
                    (12, "Cut"),
                    (0, "Left"),
                    (2, "Down"),
                    (3, "Right"),
                    (4, "Copy"),
                    (13, "Previous word"),
                    (15, "Backspace"),
                    (14, "Next word"),
                    (5, "Paste"),
                ] {
                    add(Edit(i), label);
                }
                if s.prefs.clipboard && app.normal.is_none() {
                    add(Open(Page::Clips), "Clipboard");
                }
                "Edit text".into()
            }
            Page::Word => {
                for (i, label) in [
                    "lowercase",
                    "Capitalize",
                    "UPPERCASE",
                    "Learn",
                    "More often",
                    "Less often",
                    "Favorite",
                    "Never",
                    "Always lower",
                    "Always Title",
                    "Always CAPS",
                ]
                .iter()
                .enumerate()
                {
                    if i >= 3 || app.selected != usize::MAX {
                        add(Rate(i), label);
                    }
                }
                app.alternatives.first().cloned().unwrap_or_default()
            }
            Page::Files => {
                use files::Data::*;
                add(Data(Import), "Import words");
                add(Data(Export), "Export words");
                add(
                    Data(Toggle),
                    if s.record {
                        "Stop recording"
                    } else {
                        "Save misreads"
                    },
                );
                if !s.swipes.is_empty() {
                    add(Data(ExportSwipes), "Export swipes");
                    add(Data(Clear), "Clear swipes");
                }
                format!("My data · {} KB", s.swipes.len().div_ceil(1024))
            }
            Page::Consent => {
                cols = 1;
                add(
                    Open(Page::Files),
                    "Save corrected words and finger paths on this device?",
                );
                add(Data(files::Data::Agree), "Enable recording");
                add(Open(Page::Files), "Cancel");
                "Misread swipes".into()
            }
            Page::Clear => {
                add(Data(files::Data::ConfirmClear), "Delete");
                add(Open(Page::Files), "Cancel");
                "Clear saved swipes?".into()
            }
            Page::Words => {
                if app.normal.is_none() {
                    add(Open(Page::Files), "My data");
                }
                for (i, w) in app.words.iter().enumerate() {
                    add(Word(i), w);
                }
                if app.words.is_empty() {
                    "No learned words yet"
                } else {
                    "My words"
                }
                .into()
            }
            Page::Choices => {
                rows = 4;
                for (i, w) in app.alternatives.iter().enumerate() {
                    add(Pick(i), w);
                }
                "Alternatives".into()
            }
            Page::Emoji => {
                cols = 9;
                rows = 4;
                add(Find, "Find");
                add(Recent, "Past");
                add(Open(Page::Emoji), "All");
                if app.query == "*" {
                    for w in &s.recent {
                        if let Some(i) = app.emoji.iter().position(|&e| e == w) {
                            add(Emoji(i), w);
                        }
                    }
                } else {
                    let query = app.query.to_lowercase();
                    for (i, line) in EMOJI.lines().enumerate() {
                        if line.contains(&query) {
                            add(Emoji(i), app.emoji[i]);
                        }
                    }
                }
                match app.query.as_str() {
                    "" => "Emoji".into(),
                    "*" => "Recent".into(),
                    q => q.into(),
                }
            }
            _ => return,
        };
        let back = match app.page {
            Page::Clips => Page::Edit,
            Page::Design => Page::Theme,
            Page::RemoveTheme => Page::Design,
            Page::Files => Page::Words,
            Page::Consent | Page::Clear => Page::Files,
            Page::Menu | Page::Emoji | Page::Word | Page::Choices => Page::Letters,
            _ => Page::Menu,
        };
        self.button(app, Open(back), rect(2., 2., 70., 49.), "Back", 28., false);
        let size = rows * cols;
        let pages = items.len().div_ceil(size).max(1);
        app.offset = app.offset.min(pages - 1);
        let mut title = if app.notice.is_empty() {
            title
        } else {
            app.notice.into()
        };
        if pages > 1 {
            title = format!("{title}   {} / {pages}", app.offset + 1);
            if app.offset > 0 {
                self.button(app, Prev, rect(369., 2., 50., 49.), "Back", 26., false);
            }
            if app.offset + 1 < pages {
                self.button(app, Next, rect(420., 2., 50., 49.), "Next", 26., false);
            }
        }
        let title_area = if pages > 1 {
            rect(79., 0., 285., 54.)
        } else {
            rect(75., 0., 390., 54.)
        };
        self.text(title_area, &title, 21., self.fg);
        self.button(
            app,
            Open(Page::Letters),
            rect(471., 2., 67., 49.),
            "ABC",
            17.,
            true,
        );
        self.grid(
            app,
            area,
            cols,
            rows,
            items
                .into_iter()
                .skip(app.offset * size)
                .take(size)
                .collect(),
        );
    }
}
