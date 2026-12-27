use super::*;
use noortype_engine::{
    composer::Rating,
    gestures::{BackspaceAction, CursorStep},
    spacing::Edit,
};
use unicode_segmentation::UnicodeSegmentation;

fn preceding(text: &str) -> std::ops::Range<usize> {
    let rest = text.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’');
    let prefix = rest.trim_end_matches(|c: char| c.is_alphanumeric() || c == '\'' || c == '’');
    prefix.len()..rest.len()
}

impl App {
    pub(crate) fn refresh(&mut self) {
        self.history.clear();
        if self.secure || self.search {
            return;
        }
        let mut end = self.before.len();
        for later in 0..4 {
            let range = preceding(&self.before[..end]);
            if range.is_empty() {
                break;
            }
            end = range.start;
            let options = self
                .kb
                .composer
                .alternatives(&self.before[range.clone()], later)
                .into_iter()
                .map(|s| s.text)
                .collect();
            self.history.push(Word { range, options });
        }
    }

    pub(crate) fn predict(&mut self) {
        if self.current.is_empty() {
            self.checkpoint();
            self.remove_selection();
        }
        self.current = self
            .kb
            .composer
            .suggestions(12, self.now)
            .into_iter()
            .map(|s| s.text)
            .collect();
        for completion in self.kb.composer.completions(4, self.now) {
            if !self.current.contains(&completion.text) {
                self.current.push(completion.text);
            }
        }
    }

    fn apply(&mut self, edit: Edit) {
        for _ in 0..edit.remove {
            self.before.pop();
        }
        self.before.push_str(&edit.insert);
    }

    pub(crate) fn settle(&mut self) {
        if let Some(word) = self.current.first().cloned() {
            self.commit(&word);
        }
    }

    fn commit(&mut self, word: &str) {
        self.remember(word);
        self.current.clear();
        let edit = self.kb.spacing.word(&self.before, word);
        self.apply(edit);
        self.kb.composer.commit(word, self.now);
        self.times.push(self.now);
        self.dirty = true;
        self.refresh();
    }

    pub(crate) fn visible(&self) -> String {
        let mut text = self.before.clone();
        if let Some(word) = self.current.first() {
            if self.kb.spacing.space_before_word(&text, word) {
                text.push(' ');
            }
            text.push_str(word);
        }
        text
    }

    pub(crate) fn tell(&mut self) {
        let lock = self.shift() == Shift::Lock;
        self.kb.composer.set_text_before(&self.before, self.now);
        if lock {
            self.kb.composer.set_shift(Shift::Lock);
        }
        self.refresh();
    }

    // Only remember explicit clipboard operations, never read the system
    // clipboard in the background. Pinned items are the only ones saved.
    pub(crate) fn remember_clip(&mut self, text: &str) {
        if self.secure
            || self.normal.is_some()
            || self.search
            || !self.settings.prefs.clipboard
            || text.trim().is_empty()
            || text.len() > 20000
            || self.settings.pinned.iter().any(|s| s == text)
        {
            return;
        }
        self.clips.retain(|s| s != text);
        self.clips.insert(0, text.to_string());
        self.clips.truncate(30);
    }
    pub fn paste(&mut self, text: &str) {
        self.remember_clip(text);
        self.insert(text);
    }

    pub fn insert(&mut self, text: &str) {
        if self.secure {
            return;
        }
        if self.search {
            self.query.push_str(text);
            return;
        }
        self.settle();
        self.checkpoint();
        self.remove_selection();
        self.before.push_str(text);
        self.kb.spacing.reset();
        self.tell();
    }

    pub(crate) fn type_char(&mut self, mut c: char) {
        if self.search {
            if c == '\n' {
                if self.naming {
                    self.name_done();
                } else {
                    self.open(Page::Emoji);
                }
            } else {
                self.query.push(c);
            }
            return;
        }
        if self.secure {
            if self.shift() != Shift::None {
                c = noortype_engine::text::to_upper(c);
                if self.shift() == Shift::Next {
                    self.kb.composer.set_shift(Shift::None);
                }
            }
            self.command = format!("type{c}");
            return;
        }
        self.settle();
        if self.peck {
            if self.shift() != Shift::None {
                c = noortype_engine::text::to_upper(c);
            }
            self.insert(&c.to_string());
            return;
        }
        if !self.settings.prefs.curly && matches!(c, '\'' | '"') {
            self.insert(&c.to_string());
            return;
        }
        self.checkpoint();
        self.remove_selection();
        let edit = if c == ' ' {
            self.kb.spacing.space(&self.before, self.now)
        } else {
            self.kb.spacing.character(&self.before, c)
        };
        self.apply(edit);
        self.tell();
    }

    pub fn arrow(&mut self, i: usize) {
        if i < 4 {
            self.activate(Action::Edit(i));
        }
    }
    pub fn back(&mut self) {
        self.erase(BackspaceAction::DeleteLetter);
    }

    pub(crate) fn erase(&mut self, action: BackspaceAction) {
        if self.secure {
            self.command = "back".into();
            return;
        }
        if self.search {
            self.query.pop();
            return;
        }
        if action == BackspaceAction::Restore {
            if let Some(text) = self.deleted.pop() {
                self.insert(&text);
            }
            return;
        }
        if self.editor.selected {
            self.command = "edit0:15".into();
            return;
        }
        if self.kb.composer.undo() {
            self.predict();
            return;
        }
        self.checkpoint();
        if self.remove_selection() {
            return;
        }
        if action == BackspaceAction::DeleteWord
            && !self.peck
            && self
                .history
                .first()
                .is_some_and(|w| self.before[w.range.end..].trim().is_empty())
        {
            self.corrected(0, None);
        }
        let text = &self.before;
        let Some((last, _)) = text.grapheme_indices(true).next_back() else {
            return;
        };
        let pos = if action == BackspaceAction::DeleteWord && !self.peck {
            let range = preceding(text);
            if range.is_empty() || !text[range.end..].trim().is_empty() {
                last
            } else {
                self.kb.composer.delete_last(self.now);
                range.start
            }
        } else {
            last
        };
        self.deleted.push(self.before.split_off(pos));
        self.kb.spacing.reset();
        self.tell();
    }

    pub(crate) fn cursor(&mut self, step: CursorStep) {
        self.settle();
        let before = &self.before;
        let after = &self.after;
        let column = before.rsplit('\n').next().unwrap().graphemes(true).count();
        let offset = |line: &str| {
            line.grapheme_indices(true)
                .nth(column)
                .map_or(line.len(), |(i, _)| i)
        };
        match step {
            CursorStep::Left => {
                if let Some((i, _)) = before.grapheme_indices(true).next_back() {
                    self.after.insert_str(0, &self.before.split_off(i));
                }
            }
            CursorStep::Right => {
                if let Some(c) = after.graphemes(true).next() {
                    self.before.push_str(c);
                    self.after.drain(..c.len());
                }
            }
            CursorStep::Up => {
                if let Some((prev, _)) = before.rsplit_once('\n') {
                    let line = prev.rsplit('\n').next().unwrap();
                    let pos = prev.len() - line.len() + offset(line);
                    self.after.insert_str(0, &self.before.split_off(pos));
                }
            }
            CursorStep::Down => {
                if let Some((_, next)) = after.split_once('\n') {
                    let pos = after.len() - next.len() + offset(next.split('\n').next().unwrap());
                    self.before.push_str(&after[..pos]);
                    self.after.drain(..pos);
                }
            }
        }
        self.kb.spacing.reset();
        self.tell();
    }

    pub(crate) fn word_menu(&mut self, index: usize, held: bool) {
        let open = !self.current.is_empty();
        let options = if open && index == 0 {
            self.current.clone()
        } else if let Some(w) = self.history.get(index - usize::from(open)) {
            w.options.clone()
        } else {
            return;
        };
        self.settle();
        self.selected = index;
        self.alternatives = options;
        self.open(if held { Page::Word } else { Page::Choices });
    }

    fn replace(&mut self, text: &str) {
        self.checkpoint();
        self.editor.anchor = None;
        self.corrected(self.selected, Some(text));
        if let Some(word) = self.history.get(self.selected) {
            let from = &self.before[word.range.clone()];
            self.kb
                .composer
                .replace(from, text, self.selected, self.now);
            self.before.replace_range(word.range.clone(), text);
            self.refresh();
            self.dirty = true;
        }
    }

    pub(crate) fn activate(&mut self, key: Action) {
        use Action::*;
        use noortype_engine::text::Shift;
        match key {
            Letter(c) | Type(c) => self.type_char(c),
            Space => self.type_char(' '),
            Enter => self.type_char('\n'),
            Erase => self.back(),
            Shift => {
                let shift = if self.now - self.shift_time < 0.3 {
                    Shift::Lock
                } else if self.shift() == Shift::None {
                    Shift::Next
                } else {
                    Shift::None
                };
                self.shift_time = if shift == Shift::Lock { -1. } else { self.now };
                self.kb.composer.set_shift(shift);
                if !self.current.is_empty() {
                    self.predict();
                }
            }
            Peck => {
                self.settle();
                self.peck = !self.peck;
                self.settings.prefs.peck = self.peck;
                self.dirty = true;
                self.kb.spacing.reset();
                self.configure();
            }
            Private => {
                self.private();
                self.open(Page::Letters);
            }
            Open(page) => {
                self.settle();
                self.open(page);
            }
            Option(i) => {
                let s = &mut self.settings;
                if i == 9 {
                    s.dimensions[s.landscape as usize].scale = None;
                }
                match i {
                    0 => {
                        if !s.caps {
                            s.caps = true;
                            s.prefs.field_caps = false;
                        } else if !s.prefs.field_caps {
                            s.prefs.field_caps = true;
                        } else {
                            s.caps = false;
                            s.prefs.field_caps = false;
                        }
                    }
                    1 => s.space = !s.space,
                    2 => {
                        s.prefs.pause = None;
                        s.pause = (s.pause + 1) % 4;
                    }
                    3 => s.digits = !s.digits,
                    4 => s.compact = !s.compact,
                    5 => s.flicks = !s.flicks,
                    6 if s.landscape => s.wide_shape = (s.wide_shape + 1) % 4,
                    6 => s.shape = (s.shape + 1) % 4,
                    7 => s.motion = !s.motion,
                    8 => s.speed = !s.speed,
                    9 if s.landscape => s.wide_height = (s.wide_height + 1) % SCALES.len(),
                    9 => s.height = (s.height + 1) % SCALES.len(),
                    10 => {
                        if s.flow {
                            s.flow = false;
                            s.prefs.list = false;
                        } else if !s.prefs.list {
                            s.prefs.list = true;
                        } else {
                            s.flow = true;
                            s.prefs.list = false;
                        }
                    }
                    _ if s.haptics && s.prefs.strength < 2 => s.prefs.strength += 1,
                    _ => {
                        s.prefs.strength = 0;
                        s.haptics = !s.haptics;
                    }
                }
                self.configure();
                self.dirty = true;
            }
            Preference(pref) => self.preference(pref),
            Tune(_) => (),
            Phrase(i) => {
                if let Some(phrase) = self.kb.composer.next_phrases().get(i) {
                    for word in &phrase.words {
                        self.commit(word);
                    }
                }
            }
            Drag(handle) => self.resize(handle, self.settings.size(), Vec2::ZERO, Vec2::ZERO),
            Style(action) => self.style(action),
            Shade(i) => {
                if let Some(index) = self.settings.selected()
                    && i >= 3
                {
                    let s = &mut self.settings.themes.own[index];
                    match i {
                        3 => s[Part::Corner] = (s[Part::Corner] + 40) % 401,
                        4 => s[Part::Gap] = (s[Part::Gap] + 10) % 81,
                        _ => s[Part::Accent] = 0xff000000 | view::ACCENTS[i - 5],
                    }
                    self.dirty = true;
                    return;
                }
                if i < 3 {
                    let t = &mut self.settings.themes;
                    t.system = false;
                    t.day = None;
                    if t.dark {
                        t.night = None;
                    }
                }
                let s = &mut self.settings;
                match i {
                    0 => {
                        s.light = true;
                        s.rainbow = false
                    }
                    1 => {
                        s.light = false;
                        s.rainbow = false
                    }
                    2 => {
                        s.light = false;
                        s.rainbow = true
                    }
                    3 => s.radius = (s.radius + 1) % 4,
                    4 => s.gap = (s.gap + 1) % 4,
                    _ => s.accent = i - 5,
                }
                self.dirty = true;
            }
            Bar(i) => self.word_menu(i, false),
            Slot(i) => {
                self.word_menu(0, false);
                if self.page == Page::Choices {
                    self.activate(Pick(i));
                }
            }
            Pick(i) => {
                if let Some(text) = self.alternatives.get(i).cloned() {
                    if self.page == Page::Choices {
                        self.replace(&text);
                    } else {
                        self.commit(&text);
                    }
                }
                self.open(Page::Letters);
            }
            Prev => self.offset = self.offset.saturating_sub(1),
            Next => self.offset += 1,
            Find => {
                self.open(Page::Letters);
                self.set_search(true);
                self.query.clear();
            }
            Recent => {
                self.query.clear();
                self.offset = 0;
                self.query.push('*');
            }
            Emoji(i) => {
                let glyph = self.emoji[i];
                if self.replace_emoji
                    && let Some(w) = self.history.first()
                {
                    let range = w.range.clone();
                    self.checkpoint();
                    self.editor.anchor = None;
                    self.before.replace_range(range, glyph);
                    self.kb.spacing.reset();
                    self.tell();
                } else {
                    self.insert(glyph);
                }
                self.kb.spacing.expect();
                if self.normal.is_none() {
                    let recent = &mut self.settings.recent;
                    recent.retain(|s| s != glyph);
                    recent.insert(0, glyph.to_string());
                    recent.truncate(24);
                    self.dirty = true;
                }
                self.open(Page::Letters);
            }
            Word(i) => {
                self.alternatives = vec![self.words[i].clone()];
                self.selected = usize::MAX;
                self.open(Page::Word);
            }
            Rate(i) => {
                if let Some(word) = self.alternatives.first().cloned() {
                    let before = self
                        .history
                        .get(self.selected)
                        .map_or("", |w| &self.before[..w.range.start]);
                    match i {
                        0..=2 | 8..=10 => {
                            let form = match i {
                                0 | 8 => word.to_lowercase(),
                                1 | 9 => {
                                    let lower = word.to_lowercase();
                                    let mut chars = lower.chars();
                                    chars
                                        .next()
                                        .into_iter()
                                        .map(noortype_engine::text::to_upper)
                                        .chain(chars)
                                        .collect()
                                }
                                _ => word.to_uppercase(),
                            };
                            if i >= 8 {
                                self.kb.composer.rate(&form, Rating::Learn);
                            }
                            if self.selected != usize::MAX && form != word {
                                self.replace(&form);
                            }
                        }
                        3 => {
                            let written = self.kb.composer.written_as(&word, before);
                            self.kb.composer.rate(&written, Rating::Learn);
                        }
                        4..=7 => self.kb.composer.rate(
                            &word,
                            [Rating::Up, Rating::Down, Rating::Favorite, Rating::Never][i - 4],
                        ),
                        _ => return,
                    }
                    self.dirty = true;
                }
                self.open(if self.selected == usize::MAX {
                    Page::Words
                } else {
                    Page::Letters
                });
            }
            Data(d) => self.data(d),
            Clip(i) if self.normal.is_none() => {
                if let Some(text) = self
                    .settings
                    .pinned
                    .iter()
                    .chain(&self.clips)
                    .nth(i)
                    .cloned()
                {
                    self.insert(&text);
                    self.open(Page::Letters);
                }
            }
            Pin(i) if self.normal.is_none() => {
                let pins = &mut self.settings.pinned;
                if i < pins.len() {
                    self.clips.insert(0, pins.remove(i));
                    self.clips.truncate(30);
                } else if i - pins.len() < self.clips.len() {
                    pins.insert(0, self.clips.remove(i - pins.len()));
                }
                self.dirty = true;
            }
            ClearClips => self.clips.clear(),
            Clip(_) | Pin(_) => (),
            Edit(i) => self.edit(i),
        }
    }
}
