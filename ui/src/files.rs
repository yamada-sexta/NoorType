//! Text formats shared with the Android keyboard and engine/examples/replay.rs.
use super::*;
use std::{collections::VecDeque, fmt::Write};

pub const MAX_IMPORT: usize = 8 * 1024 * 1024;
const MAX_RECORDING: usize = 2_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Document {
    Words,
    Swipes,
    Theme,
}

impl Document {
    pub fn name(self) -> &'static str {
        match self {
            Self::Words => "noortype-words.txt",
            Self::Swipes => "misread-swipes.txt",
            Self::Theme => "noortype-theme.txt",
        }
    }
}

#[derive(Serialize)]
pub struct Transfer {
    pub kind: Document,
    pub export: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Data {
    Import,
    Export,
    Toggle,
    Agree,
    ExportSwipes,
    Clear,
    ConfirmClear,
}

#[derive(Default)]
pub(crate) struct Recording {
    // Only retain points for the current word, then up to 20 possible corrections.
    down: BTreeMap<i32, Stroke>,
    lifted: VecDeque<Stroke>,
    words: VecDeque<Sample>,
    deleted: Option<(Sample, f64)>,
}

struct Stroke {
    id: i32,
    points: Vec<(f32, f32, f64)>,
}

struct Sample {
    text: String,
    keys: String,
    guesses: String,
    strokes: String,
}

impl Recording {
    pub(crate) fn cancel(&mut self, id: i32) {
        self.down.remove(&id);
    }
    pub(crate) fn point(&mut self, id: i32, phase: u8, x: f32, y: f32, time: f64) {
        if phase == 0 {
            self.down.insert(id, Stroke { id, points: vec![] });
        }
        let Some(s) = self.down.get_mut(&id) else {
            return;
        };
        if s.points.len() < 2048 || phase == 2 {
            s.points.push((x, y, time));
        }
        if phase == 2 {
            self.lifted.push_back(self.down.remove(&id).unwrap());
            if self.lifted.len() > 80 {
                self.lifted.pop_front();
            }
        }
    }
}

// Composer::save writes six sections, each terminated by a blank line.
// Validate before calling load, which replaces phrase and correction history.
fn valid_words(data: &str) -> bool {
    if data.len() > MAX_IMPORT || data.contains('\0') {
        return false;
    }
    let mut section = 0;
    for line in data.lines() {
        if line.is_empty() {
            section += 1;
            continue;
        }
        let mut f = line.split('\t');
        let word = f.next().unwrap();
        if word.is_empty() || word.len() > 1024 || line.len() > 16384 {
            return false;
        }
        let number =
            |v: Option<&str>| v.is_some_and(|s| s.parse::<f64>().is_ok_and(f64::is_finite));
        if !match section {
            0 | 2 => number(f.next()) && number(f.next()),
            1 => {
                number(f.next())
                    && number(f.next())
                    && f.next()
                        .is_some_and(|s| s.chars().all(|c| matches!(c, '1' | '3')))
            }
            3 => true,
            4 => number(f.next()),
            5 => f.next().is_some(),
            _ => false,
        } {
            return false;
        }
    }
    section == 6
}

impl App {
    pub fn export(&self, kind: Document) -> Option<String> {
        if self.secure || self.normal.is_some() {
            return None;
        }
        Some(match kind {
            Document::Words => self.kb.composer.save(),
            Document::Theme => self.settings.skin().write(),
            Document::Swipes => self.settings.swipes.clone(),
        })
    }

    pub fn import(&mut self, kind: Document, data: &str) -> bool {
        if self.secure || self.normal.is_some() {
            return false;
        }
        if kind == Document::Theme {
            if data.len() <= MAX_IMPORT
                && let Some(s) = Skin::read(data)
            {
                self.add_skin(s);
                return true;
            }
            self.notice = "Invalid theme";
            return false;
        }
        if kind != Document::Words || !valid_words(data) {
            self.notice = "Invalid words file";
            return false;
        }
        self.kb.composer.load(data);
        self.refresh();
        self.dirty = true;
        self.open(Page::Words);
        self.notice = "Words imported";
        true
    }

    pub fn file_failed(&mut self) {
        self.notice = "File unavailable";
    }

    pub(crate) fn data(&mut self, action: Data) {
        if self.secure || self.normal.is_some() {
            return;
        }
        use Data::*;
        match action {
            Import | Export | ExportSwipes => {
                self.file = Some(Transfer {
                    kind: if action == ExportSwipes {
                        Document::Swipes
                    } else {
                        Document::Words
                    },
                    export: action != Import,
                });
            }
            Toggle if !self.settings.record => self.open(Page::Consent),
            Toggle | Agree => {
                self.settings.record = action == Agree;
                self.recording = Recording::default();
                self.dirty = true;
                self.open(Page::Files);
            }
            Clear => self.open(Page::Clear),
            ConfirmClear => {
                self.settings.swipes.clear();
                self.recording = Recording::default();
                self.dirty = true;
                self.open(Page::Files);
            }
        }
    }

    pub(crate) fn recording(&self) -> bool {
        self.settings.record && self.normal.is_none() && !self.secure && !self.search
    }

    fn sample(&mut self) -> Option<Sample> {
        let text = self.current.first()?.clone();
        let engine = self.kb.composer.engine.strokes();
        let start = engine.iter().map(|s| s.start_time).min_by(f64::total_cmp)?;
        let mut strokes = String::new();
        for s in engine {
            let i = self.recording.lifted.iter().position(|p| {
                p.points[0].2 == s.start_time && p.points.last().unwrap().2 == s.end_time
            })?;
            let stroke = self.recording.lifted.remove(i)?;
            let _ = write!(strokes, "\t{}", stroke.id);
            for (x, y, t) in stroke.points {
                let _ = write!(strokes, " {x:.1},{y:.1},{:.1}", (t - start) * 1000.);
            }
        }
        let mut keys = format!("keys\t{WIDTH}");
        for (key, r) in &self.bounds {
            let c = match key {
                Action::Letter(c) => *c,
                Action::Space => ' ',
                _ => continue,
            };
            let _ = write!(
                keys,
                "\t{},{},{},{},{}",
                c as u32,
                r.left(),
                r.top(),
                r.right(),
                r.bottom()
            );
        }
        Some(Sample {
            text,
            keys,
            guesses: self.current.join("|"),
            strokes,
        })
    }

    fn correction(&mut self, sample: &Sample, to: &str, how: &str) {
        if sample.text.eq_ignore_ascii_case(to) || to.contains(['\n', '\r', '\t']) {
            return;
        }
        let line = format!(
            "{}\nword\t{how}\t{}\t{to}\t{}{}\n",
            sample.keys, sample.text, sample.guesses, sample.strokes
        );
        if self.settings.swipes.len() + line.len() <= MAX_RECORDING {
            self.settings.swipes.push_str(&line);
            self.dirty = true;
        }
    }

    pub(crate) fn remember(&mut self, word: &str) {
        if !self.recording() {
            return;
        }
        let Some(mut s) = self.sample() else { return };
        if let Some((previous, time)) = self.recording.deleted.take()
            && self.now - time < 13.
        {
            self.correction(&previous, word, "retyped");
        }
        self.correction(&s, word, "chosen");
        s.text = word.to_owned();
        self.recording.words.push_front(s);
        self.recording.words.truncate(20);
    }

    pub(crate) fn corrected(&mut self, index: usize, to: Option<&str>) {
        if !self.recording() {
            return;
        }
        let Some(word) = self.history.get(index) else {
            return;
        };
        let from = &self.before[word.range.clone()];
        let Some(i) = self.recording.words.iter().position(|s| s.text == from) else {
            return;
        };
        let mut s = self.recording.words.remove(i).unwrap();
        if let Some(to) = to {
            self.correction(&s, to, "chosen");
            s.text = to.to_owned();
            self.recording.words.insert(i, s);
        } else {
            self.recording.deleted = Some((s, self.now));
        }
    }
}
