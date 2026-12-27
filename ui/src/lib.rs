//! A Nori keyboard. The host supplies a clock, a text connection and a canvas.
#[cfg(target_os = "android")]
mod android;
mod arc;
mod edit;
mod editor;
mod files;
use files::{Data, Recording};
pub use files::{Document, MAX_IMPORT, Transfer};
mod input;
mod preferences;
use preferences::{Preference, Preferences, Slider};
mod quick;
mod resize;
use resize::{Dimensions, Handle};
mod theme;
use theme::{Library, Part, Skin, StyleAction};
mod view;
#[cfg(target_arch = "wasm32")]
mod web;

use noortype_engine::{keyboard::Keyboard, text::Shift};
use nori::{
    button::Button,
    input::{Dispatcher, Targets},
};
use panko_geometry::{Rect, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use view::Draw;

const WORDS: &str = include_str!("../../app/src/main/assets/words.tsv");
const EMOJI: &str = include_str!("../../app/src/main/assets/emoji_words.tsv");
pub const WIDTH: f32 = 540.;
pub const HEIGHT: f32 = 270.;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
enum Page {
    #[default]
    Letters,
    Symbols,
    More,
    Numbers,
    Menu,
    Resize,
    Tune,
    Settings,
    Theme,
    Design,
    Color,
    Tint,
    RemoveTheme,
    Emoji,
    Words,
    Files,
    Consent,
    Clear,
    Choices,
    Word,
    Edit,
    Clips,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Letter(char),
    Type(char),
    Space,
    Shift,
    Erase,
    Enter,
    Peck,
    Private,
    Open(Page),
    Option(usize),
    Preference(Preference),
    Tune(Slider),
    Phrase(usize),
    Shade(usize),
    Bar(usize),
    Pick(usize),
    Slot(usize),
    Prev,
    Next,
    Find,
    Recent,
    Emoji(usize),
    Rate(usize),
    Word(usize),
    Edit(usize),
    Clip(usize),
    Pin(usize),
    ClearClips,
    Data(Data),
    Drag(Handle),
    Style(StyleAction),
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    light: bool,
    themes: Library,
    prefs: Preferences,
    rainbow: bool,
    compact: bool,
    digits: bool,
    flicks: bool,
    caps: bool,
    space: bool,
    pause: usize,
    shape: usize,
    wide_shape: usize,
    wide_height: usize,
    dimensions: [Dimensions; 2],
    #[serde(skip)]
    landscape: bool,
    motion: bool,
    haptics: bool,
    speed: bool,
    gap: usize,
    radius: usize,
    accent: usize,
    height: usize,
    flow: bool,
    recent: Vec<String>,
    pinned: Vec<String>,
    learned: String,
    record: bool,
    swipes: String,
}

impl Settings {
    fn shape(&self) -> usize {
        if self.landscape {
            self.wide_shape
        } else {
            self.shape
        }
    }
    fn height(&self) -> usize {
        if self.landscape {
            self.wide_height
        } else {
            self.height
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            light: false,
            themes: Library::default(),
            prefs: Preferences::default(),
            rainbow: false,
            compact: false,
            digits: false,
            flicks: false,
            caps: true,
            space: true,
            pause: 1,
            shape: 0,
            wide_shape: 0,
            wide_height: 1,
            dimensions: [Dimensions::default(); 2],
            landscape: false,
            motion: true,
            haptics: false,
            speed: false,
            gap: 1,
            radius: 1,
            accent: 0,
            height: 1,
            flow: true,
            recent: vec![],
            pinned: vec![],
            learned: String::new(),
            record: false,
            swipes: String::new(),
        }
    }
}

const PAUSES: [u32; 4] = [90, 250, 400, 600];
const SCALES: [f32; 4] = [0.82, 1., 1.16, 1.32];
struct Finger {
    dispatch: Dispatcher<Action>,
    dimensions: Dimensions,
    key: Action,
    start: Vec2,
    point: Vec2,
    time: f64,
    dragged: bool,
    choosing: bool,
    held: bool,
}
struct Mark {
    id: i32,
    point: Vec2,
    time: f64,
    end: bool,
}
struct Word {
    range: std::ops::Range<usize>,
    options: Vec<String>,
}

#[derive(Serialize)]
pub struct Frame {
    pub draw: Vec<Draw>,
    pub active: bool,
    pub height: f32,
    pub before: String,
    pub after: String,
    pub command: String,
    pub copy: Option<String>,
    pub anchor: Option<usize>,
    pub file: Option<Transfer>,
    pub dark: bool,
    pub private: bool,
    pub haptics: bool,
    pub strength: usize,
    pub ticks: bool,
    pub sound: bool,
    pub round: bool,
}

pub struct App {
    settings: Settings,
    editor: editor::Editor,
    kb: Keyboard,
    normal: Option<Keyboard>,
    before: String,
    after: String,
    current: Vec<String>,
    history: Vec<Word>,
    selected: usize,
    alternatives: Vec<String>,
    deleted: Vec<String>,
    peck: bool,
    shift_time: f64,
    now: f64,
    last_up: f64,
    times: Vec<f64>,
    clips: Vec<String>,
    page: Page,
    offset: usize,
    query: String,
    search: bool,
    naming: bool,
    edit_part: Part,
    original: Option<Skin>,
    tint: [f32; 3],
    replace_emoji: bool,
    emoji: Vec<&'static str>,
    quick: Option<quick::Quick>,
    emoji_start: f64,
    words: Vec<String>,
    fingers: BTreeMap<i32, Finger>,
    trail: Vec<Mark>,
    choices: Vec<char>,
    choice: Option<usize>,
    targets: Targets<Action>,
    buttons: Vec<Button>,
    bounds: Vec<(Action, Rect)>,
    command: String,
    dirty: bool,
    secure: bool,
    private_field: bool,
    field_caps: bool,
    notice: &'static str,
    recording: Recording,
    file: Option<Transfer>,
    last_frame: f64,
}

impl App {
    pub fn new(saved: &str) -> Self {
        let mut settings: Settings = serde_json::from_str(saved).unwrap_or_default();
        let mut kb = Keyboard::new(WORDS);
        if !settings.learned.is_empty() {
            kb.composer.load(&settings.learned);
        }
        settings.learned.clear();
        let n = settings.themes.own.len();
        settings.themes.day = settings.themes.day.filter(|&i| i < n);
        settings.themes.night = settings.themes.night.filter(|&i| i < n);
        settings.pause %= PAUSES.len();
        settings.shape %= 4;
        settings.dimensions[0].constrain(false);
        settings.dimensions[1].constrain(true);
        settings.wide_shape %= 4;
        settings.wide_height %= SCALES.len();
        settings.accent %= 5;
        settings.height %= SCALES.len();
        settings.radius %= 4;
        settings.gap %= 4;
        settings.prefs.curve %= 4;
        settings.prefs.strength %= 3;
        settings.prefs.jiggle = settings.prefs.jiggle.min(10);
        settings.prefs.hold = settings.prefs.hold.clamp(200, 800);
        settings.prefs.light = settings.prefs.light.min(100);
        settings.prefs.sink = settings.prefs.sink.min(100);
        settings.prefs.pause = settings.prefs.pause.map(|p| p.clamp(50, 500));
        let peck = settings.prefs.peck;
        let mut app = Self {
            settings,
            editor: editor::Editor::default(),
            kb,
            normal: None,
            before: String::new(),
            after: String::new(),
            current: vec![],
            history: vec![],
            selected: 0,
            alternatives: vec![],
            deleted: vec![],
            peck,
            shift_time: -1.,
            now: 0.,
            last_up: 0.,
            times: vec![],
            clips: vec![],
            page: Page::Letters,
            offset: 0,
            query: String::new(),
            search: false,
            naming: false,
            edit_part: Part::Background,
            original: None,
            tint: [0.5; 3],
            replace_emoji: false,
            quick: None,
            emoji_start: -1.,
            emoji: EMOJI
                .lines()
                .filter_map(|l| l.split_once('\t').map(|(e, _)| e))
                .collect(),
            words: vec![],
            fingers: BTreeMap::new(),
            trail: vec![],
            choices: vec![],
            choice: None,
            targets: Targets::default(),
            buttons: vec![],
            bounds: vec![],
            command: String::new(),
            dirty: false,
            secure: false,
            private_field: false,
            field_caps: true,
            notice: "",
            recording: Recording::default(),
            file: None,
            last_frame: 0.,
        };
        app.configure();
        app
    }

    fn configure(&mut self) {
        let caps = self.auto_caps();
        let kb = &mut self.kb;
        kb.composer.options.auto_capitals = caps && !self.peck;
        kb.composer.options.curly_quotes = self.settings.prefs.curly && !self.peck;
        let breaks = &mut kb.composer.engine.options.breaks;
        breaks.at_pauses = self.settings.space;
        breaks.pause = self.settings.pause_ms() as f32 / 1000.;
        self.geometry();
    }

    pub fn save(&mut self) -> String {
        self.settings.learned = self.normal.as_ref().unwrap_or(&self.kb).composer.save();
        let saved = serde_json::to_string(&self.settings).unwrap();
        self.settings.learned.clear();
        self.dirty = false;
        saved
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }
    pub fn height(&self) -> f32 {
        let size = self.settings.size();
        size.scale.unwrap_or(SCALES[self.settings.height()]) + size.lift
    }
    pub fn landscape(&mut self, wide: bool) {
        if wide != self.settings.landscape {
            self.cancel();
            self.settle();
            self.settings.landscape = wide;
            self.geometry();
        }
    }
    pub fn dark(&self) -> bool {
        !self.settings.light()
    }

    pub fn context(&mut self, before: &str, after: &str) {
        if self.secure {
            return;
        }
        self.cancel();
        self.current.clear();
        self.kb.composer.engine.clear();
        self.editor.anchor = None;
        self.before = before.to_owned();
        self.after = after.to_owned();
        self.recording = Recording::default();
        self.deleted.clear();
        self.kb.spacing.reset();
        self.kb.composer.set_text_before(before, self.now);
        self.refresh();
    }

    #[cfg(any(target_os = "android", test))]
    fn require_private_field(&mut self) {
        self.settings.compact = false;
        self.settings.flicks = false;
        self.private();
        self.private_field = true;
    }

    fn private(&mut self) {
        if self.private_field {
            return;
        }
        self.settle();
        if let Some(normal) = self.normal.take() {
            self.kb = normal;
        } else {
            self.normal = Some(std::mem::replace(&mut self.kb, Keyboard::new(WORDS)));
        }
        self.query.clear();
        self.alternatives.clear();
        self.words.clear();
        self.recording = Recording::default();
        self.deleted.clear();
        self.history.clear();
        self.times.clear();
        self.clips.clear();
        self.editor.clear();
        self.configure();
        let context = if self.normal.is_some() {
            self.before.as_str()
        } else {
            ""
        };
        self.kb.composer.set_text_before(context, self.now);
        self.kb.spacing.reset();
    }

    fn shift(&self) -> Shift {
        if self.search {
            Shift::None
        } else {
            self.kb.composer.shift()
        }
    }

    fn set_search(&mut self, active: bool) {
        if self.search != active {
            self.search = active;
            if self.settings.compact {
                self.geometry();
            }
        }
    }

    fn open(&mut self, page: Page) {
        self.notice = "";
        if page == Page::Emoji && self.page != page {
            self.emoji_start = self.now;
        }
        self.page = page;
        if page != Page::Edit {
            self.editor.selecting = false;
        }
        self.offset = 0;
        if page == Page::Words {
            self.words = self
                .kb
                .composer
                .changed_words()
                .into_iter()
                .map(|w| w.word.text)
                .collect();
        }
        if page == Page::Emoji && !self.search && !self.replace_emoji {
            self.query.clear();
        }
        if page != Page::Emoji {
            self.replace_emoji = false;
        }
        if page != Page::Letters {
            self.set_search(false);
            self.naming = false;
        }
    }
}

#[cfg(test)]
mod tests;
