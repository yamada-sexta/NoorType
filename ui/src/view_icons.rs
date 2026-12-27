//! The host uses the bundled symbol face only for these draw commands.
//! Keep button names in the Nori targets even for icon-only controls.
use super::*;
use icons::*;

impl View {
    pub(super) fn icon(&mut self, r: Rect, glyph: char, size: f32, ink: Color) {
        let p = r.center();
        let size = size.min(r.width() * 0.85).min(r.height() * 0.8);
        self.draw.push(Draw::Icon(
            p.x,
            p.y,
            size,
            r.width(),
            glyph,
            ink.to_rgba_u32(),
        ));
    }

    pub(super) fn tools(&mut self, app: &mut App, area: Rect) {
        let mut tools = vec![
            (Page::Theme, PALETTE, "Themes"),
            (Page::Edit, EDIT_NOTE, "Edit text"),
            (Page::Settings, SETTINGS, "Settings"),
        ];
        if app.settings.prefs.clipboard && app.normal.is_none() {
            tools.insert(1, (Page::Clips, CONTENT_PASTE, "Clipboard"));
        }
        let width = area.width() / tools.len() as f32;
        for (i, (page, icon, label)) in tools.into_iter().enumerate() {
            let r = rect(
                area.left() + i as f32 * width,
                area.top(),
                width,
                area.height(),
            );
            let action = Action::Open(page);
            self.target(app, action, r, label);
            let active = app.fingers.values().any(|f| f.key == action);
            self.icon(
                r,
                icon,
                26.,
                if active {
                    self.accent
                } else {
                    self.fg.alpha_multiply(0.82)
                },
            );
        }
    }

    pub(super) fn caption(
        &mut self,
        app: &App,
        key: Action,
        r: Rect,
        label: &str,
        size: f32,
        ink: Color,
    ) {
        use Action::*;
        let mode = if app.peck { TOUCH_APP } else { GESTURE };
        let active_keys = self.skin.is_some();
        let header = !active_keys && r.center().y < 52. && !matches!(app.page, Page::Resize);
        let icon = match key {
            Open(Page::Menu) if active_keys => Some(if app.normal.is_some() { LOCK } else { APPS }),
            Prev => Some(CHEVRON_LEFT),
            Next => Some(CHEVRON_RIGHT),
            Open(_) if header => Some(if r.center().x < 100. {
                ARROW_BACK
            } else {
                KEYBOARD
            }),
            Shift => Some(match app.shift() {
                noortype_engine::text::Shift::None => SHIFT,
                noortype_engine::text::Shift::Next => SHIFT_FILLED,
                noortype_engine::text::Shift::Lock => SHIFT_LOCK_FILLED,
            }),
            Erase | Edit(15) => Some(BACKSPACE),
            Enter if !app.search => Some(KEYBOARD_RETURN),
            Enter if app.search && r.width() < 150. => {
                Some(if app.naming { CHECK } else { SEARCH })
            }
            Space if !app.settings.speed => Some(if app.normal.is_some() {
                LOCK
            } else {
                SPACE_BAR
            }),
            Open(Page::Emoji) if active_keys => Some(SENTIMENT_SATISFIED),
            Peck if active_keys && r.width() < 65. => Some(mode),
            Find => Some(SEARCH),
            Recent => Some(HISTORY),
            Edit(0) => Some(ARROW_BACK),
            Edit(1) => Some(ARROW_UPWARD),
            Edit(2) => Some(ARROW_DOWNWARD),
            Edit(3) => Some(ARROW_FORWARD),
            Edit(13) => Some(KEYBOARD_DOUBLE_ARROW_LEFT),
            Edit(14) => Some(KEYBOARD_DOUBLE_ARROW_RIGHT),
            _ => None,
        };
        if let Some(glyph) = icon {
            let width = match key {
                Space => 39.,
                Shift | Enter | Erase => 33.,
                Open(Page::Emoji) => 31.,
                _ => 28.,
            };
            self.icon(r, glyph, width, ink);
            return;
        }
        let tile = match key {
            Open(Page::Settings) => Some(SETTINGS),
            Open(Page::Theme) => Some(PALETTE),
            Open(Page::Emoji) => Some(SENTIMENT_SATISFIED),
            Open(Page::Edit) => Some(EDIT_NOTE),
            Open(Page::Words) => Some(MENU_BOOK),
            Open(Page::Numbers) => Some(DIALPAD),
            Open(Page::Symbols) if !active_keys => Some(KEYBOARD_COMMAND_KEY),
            Open(Page::Clips) => Some(CONTENT_PASTE),
            Private => Some(LOCK),
            Peck => Some(mode),
            Edit(4) => Some(CONTENT_COPY),
            Edit(5) => Some(CONTENT_PASTE),
            Edit(6) => Some(TEXT_SELECT_START),
            Edit(7) => Some(TEXT_SELECT_END),
            Edit(8) => Some(UNDO),
            Edit(9) => Some(REDO),
            Edit(10) => Some(SELECT_ALL),
            Edit(11) => Some(if app.editor.selecting {
                CHECK
            } else {
                EDIT_NOTE
            }),
            Edit(12) => Some(CONTENT_CUT),
            Shade(0) => Some(LIGHT_MODE),
            Shade(1) => Some(DARK_MODE),
            Style(StyleAction::System) => Some(CONTRAST),
            Style(StyleAction::New) => Some(ADD),
            Style(StyleAction::Import) | Data(files::Data::Import) => Some(FILE_OPEN),
            Style(StyleAction::Export) | Data(files::Data::Export | files::Data::ExportSwipes) => {
                Some(IOS_SHARE)
            }
            _ => None,
        };
        if let Some(glyph) = tile {
            let tint = if ink == self.bg { ink } else { self.accent };
            if app.page == Page::Menu {
                self.icon(r.translated(Vec2::new(0., -11.)), glyph, 28., tint);
                self.text(r.translated(Vec2::new(0., 15.)), label, 16., ink);
            } else if app.page == Page::Edit || app.page == Page::Theme {
                self.icon(r.translated(Vec2::new(0., -9.)), glyph, 21., tint);
                self.text(r.translated(Vec2::new(0., 11.)), label, 14., ink);
            } else {
                let available = r.width() - 33.;
                let size = size
                    .min(16.)
                    .min(available / (label.chars().count() as f32 * 0.56));
                let offset = size * label.chars().count() as f32 * 0.28 + 5.;
                self.icon(r.translated(Vec2::new(-offset, 0.)), glyph, 22., tint);
                self.text(
                    rect(r.left() + 29., r.top(), available, r.height()),
                    label,
                    size,
                    ink,
                );
            }
        } else {
            self.text(r, label, size, ink);
        }
    }
}
