//! Theme editor controls use the host's standard palette even while editing
//! transparent or low-contrast keys. Only the preview uses the edited colors.
use super::*;
use theme::{Kind, PARTS};

impl View {
    pub(super) fn design(&mut self, app: &mut App) {
        use Action::{Open, Style};
        use StyleAction::*;
        let Some(s) = app.settings.custom().cloned() else {
            app.open(Page::Theme);
            self.panel(app);
            return;
        };
        self.button(
            app,
            Open(Page::Design),
            rect(2., 2., 65., 47.),
            "Back",
            26.,
            false,
        );
        self.button(
            app,
            Style(Reset),
            rect(394., 2., 74., 47.),
            "Reset",
            16.,
            false,
        );
        self.button(
            app,
            Open(Page::Letters),
            rect(471., 2., 67., 47.),
            "ABC",
            17.,
            true,
        );
        let p = app.edit_part;
        let tint = app.page == Page::Tint;
        let title = if tint {
            "All colors".to_owned()
        } else {
            format!("{}   {}", p.key(), s.value(p))
        };
        self.text(rect(70., 0., 320., 50.), &title, 18., self.fg);
        let labels: &[&str] = if tint {
            &["Hue", "Chroma", "Value"]
        } else {
            match p.kind() {
                Kind::Switch => &["Off / on"],
                Kind::Size(_) => &["Size"],
                Kind::Solid => &["Red", "Green", "Blue"],
                Kind::Color => &["Red", "Green", "Blue", "Alpha"],
            }
        };
        let h = 146. / labels.len() as f32;
        for (i, &name) in labels.iter().enumerate() {
            let y = 51. + i as f32 * h;
            let fraction = if tint {
                app.tint[i]
            } else {
                match p.kind() {
                    Kind::Switch => s[p] as f32,
                    Kind::Size(max) => s[p] as f32 / max as f32,
                    _ => s[p].to_be_bytes()[(i + 1) % 4] as f32 / 255.,
                }
            };
            self.target(app, Style(Channel(i)), rect(0., y, WIDTH, h), name);
            self.text(rect(0., y, 94., h), name, 15., self.fg);
            let track = y + h * 0.5;
            self.fill(rect(100., track - 4., 410., 8.), 4., self.side);
            self.fill(rect(100., track - 4., 410. * fraction, 8.), 4., self.accent);
            self.fill(
                rect(90. + 410. * fraction, track - 10., 20., 20.),
                10.,
                self.fg,
            );
        }
        let mut preview = View::new(&app.settings);
        preview.apply(&s);
        let r = rect(0., 200., WIDTH, 70.);
        preview.background(r, &s);
        for (i, label) in ["Shift", "A", "B", "C", "Space", "Enter"]
            .iter()
            .enumerate()
        {
            let bounds =
                rect(4. + i as f32 * 89., 204., 85., 62.).expand(-(s[Part::Gap] as f32) / 10.);
            let normal = (1..=3).contains(&i);
            let (a, b) = if normal {
                (Part::Key, Part::KeyBottom)
            } else {
                (Part::Special, Part::SpecialBottom)
            };
            let radius = s[Part::Corner] as f32 / 10.;
            let color = if i == 2 {
                s.color(Part::Pressed)
            } else {
                s.color(a)
            };
            preview.gradient(
                bounds,
                radius,
                color,
                if i == 2 { color } else { s.color(b) },
            );
            match i {
                0 => preview.icon(bounds, icons::SHIFT, 33., s.color(Part::Text)),
                4 => preview.icon(bounds, icons::SPACE_BAR, 36., s.color(Part::Text)),
                5 => preview.icon(bounds, icons::KEYBOARD_RETURN, 32., s.color(Part::Text)),
                _ => preview.text(bounds, label, 24., s.color(Part::Letters)),
            }
        }
        self.draw.extend(preview.draw);
    }

    pub(super) fn themes(app: &App) -> Vec<(Action, String, bool)> {
        use Action::{Open, Shade, Style};
        use StyleAction::*;
        let s = &app.settings;
        let skin = s.skin();
        let mut items = vec![];
        for (i, label) in [
            "Light", "Dark", "Rainbow", "Corners", "Gap", "Mint", "Blue", "Lilac", "Rose", "Gold",
        ]
        .iter()
        .enumerate()
        {
            let text = match i {
                3 => format!("Corners {}", skin.value(Part::Corner)),
                4 => format!("Gap {}", skin.value(Part::Gap)),
                _ => label.to_string(),
            };
            let selected = s.custom().is_none()
                && (i == s.accent + 5
                    || !s.themes.system && i == if s.rainbow { 2 } else { usize::from(!s.light) });
            items.push((Shade(i), text, selected));
        }
        for (action, name) in [
            (New, "Create"),
            (Import, "Import"),
            (Export, "Export"),
            (Classic, "Classic"),
            (Black, "Black"),
            (System, "System"),
        ] {
            if app.normal.is_none() || !matches!(action, Import | Export) {
                items.push((
                    Style(action),
                    name.to_string(),
                    action == System && s.themes.system && s.custom().is_none(),
                ));
            }
        }
        if s.custom().is_some() {
            items.push((Open(Page::Design), "Edit".into(), false));
        }
        for (i, item) in s.themes.own.iter().enumerate() {
            let name = if s.themes.night == Some(i) {
                format!("☾ {}", item.name)
            } else {
                item.name.clone()
            };
            items.push((Style(Choose(i)), name, s.selected() == Some(i)));
        }
        items
    }

    pub(super) fn parts(app: &App) -> Vec<(Action, String, bool)> {
        use Action::Style;
        use StyleAction::*;
        let mut items = vec![];
        let night = app.settings.themes.night == app.settings.selected();
        for (action, name) in [
            (Rename, "Rename"),
            (Duplicate, "Duplicate"),
            (Night, if night { "Clear night" } else { "Use at night" }),
            (Delete, "Delete"),
            (Tint, "All colors"),
            (Export, "Export"),
        ] {
            if app.normal.is_none() || action != Export {
                items.push((Style(action), name.to_string(), false));
            }
        }
        for &p in PARTS {
            items.push((Style(Edit(p)), p.key().replace('-', " "), false));
        }
        items
    }
}
