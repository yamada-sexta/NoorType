//! Standalone editors keep selection and undo history in memory. IME clients
//! own these operations and receive the corresponding native editing command.
use super::*;
use noortype_engine::gestures::CursorStep;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Default)]
pub(crate) struct Editor {
    pub external: bool,
    pub selected: bool,
    pub selecting: bool,
    pub anchor: Option<usize>,
    pub copy: Option<String>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}
#[derive(Clone, PartialEq)]
struct Snapshot {
    before: String,
    after: String,
    anchor: Option<usize>,
}

impl Editor {
    pub(crate) fn clear(&mut self) {
        *self = Self {
            external: self.external,
            ..Self::default()
        };
    }
}

impl App {
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            before: self.before.clone(),
            after: self.after.clone(),
            anchor: self.editor.anchor,
        }
    }
    pub(crate) fn checkpoint(&mut self) {
        if self.editor.external
            || self.secure
            || self.search
            || self.before.len() + self.after.len() > 262144
        {
            return;
        }
        let current = self.snapshot();
        if self.editor.undo.last() != Some(&current) {
            self.editor.undo.push(current);
            if self.editor.undo.len() > 40 {
                self.editor.undo.remove(0);
            }
            self.editor.redo.clear();
        }
    }

    fn undo_edit(&mut self, redo: bool) {
        let current = self.snapshot();
        let (from, to) = if redo {
            (&mut self.editor.redo, &mut self.editor.undo)
        } else {
            (&mut self.editor.undo, &mut self.editor.redo)
        };
        if let Some(snapshot) = from.pop() {
            to.push(current);
            self.context(&snapshot.before, &snapshot.after);
            self.editor.anchor = snapshot.anchor;
        }
    }

    pub fn external_editor(&mut self) {
        self.editor.external = true;
    }

    pub fn selection(&self) -> Option<std::ops::Range<usize>> {
        let a = self.editor.anchor?;
        let b = self.before.len();
        (a != b).then_some(a.min(b)..a.max(b))
    }

    pub fn selection_utf16(&self) -> Option<usize> {
        let a = self.editor.anchor?;
        let b = self.before.len();
        if a <= b {
            Some(self.before[..a].encode_utf16().count())
        } else {
            Some(self.before.encode_utf16().count() + self.after[..a - b].encode_utf16().count())
        }
    }

    pub fn select(&mut self, before: &str, after: &str, anchor: usize) {
        if self.secure {
            return;
        }
        if self.visible() + &self.after != before.to_owned() + after {
            self.checkpoint();
        }
        self.context(before, after);
        let mut units = 0;
        self.editor.anchor = before
            .chars()
            .chain(after.chars())
            .map(|c| {
                units += c.len_utf16();
                (units, c.len_utf8())
            })
            .take_while(|&(u, _)| u <= anchor)
            .map(|(_, n)| n)
            .sum::<usize>()
            .into();
        if self.editor.anchor == Some(before.len()) {
            self.editor.anchor = None;
        }
    }

    pub(crate) fn remove_selection(&mut self) -> bool {
        self.editor.selecting = false;
        let Some(anchor) = self.editor.anchor.take() else {
            return false;
        };
        let n = self.before.len();
        if anchor < n {
            self.before.truncate(anchor);
        } else if anchor > n {
            self.after.drain(..anchor - n);
        } else {
            return false;
        }
        self.kb.spacing.reset();
        self.tell();
        true
    }

    pub fn copy_text(&self) -> String {
        let text = self.visible() + &self.after;
        if let Some(range) = self.selection() {
            text[range].to_owned()
        } else {
            text
        }
    }

    fn move_to(&mut self, i: usize) {
        let mut text = std::mem::take(&mut self.before);
        text.push_str(&self.after);
        self.after = text.split_off(i);
        self.before = text;
        self.kb.spacing.reset();
        self.tell();
    }

    pub fn navigate(&mut self, i: usize, shift: bool) {
        self.editor.selecting = shift;
        self.edit(i);
        self.editor.selecting = false;
    }

    pub fn edit(&mut self, i: usize) {
        if self.secure || self.search {
            return;
        }
        self.settle();
        if i == 11 {
            self.editor.selecting = !self.editor.selecting;
            return;
        }
        if self.editor.external && i != 5 {
            self.command = format!("edit{}:{i}", usize::from(self.editor.selecting));
            return;
        }
        if matches!(i, 0..=3 | 6 | 7 | 13 | 14) {
            if self.editor.selecting {
                self.editor.anchor.get_or_insert(self.before.len());
            } else {
                let range = self.selection();
                self.editor.anchor = None;
                if let Some(r) = range
                    && (i == 0 || i == 3)
                {
                    self.move_to(if i == 0 { r.start } else { r.end });
                    return;
                }
            }
        }
        match i {
            0..=3 => self.cursor(
                [
                    CursorStep::Left,
                    CursorStep::Up,
                    CursorStep::Down,
                    CursorStep::Right,
                ][i],
            ),
            4 | 12 => {
                if i == 12 && self.selection().is_none() {
                    return;
                }
                let text = self.copy_text();
                self.remember_clip(&text);
                self.editor.copy = Some(text);
                self.command = "copy".into();
                if i == 12 {
                    self.checkpoint();
                    self.remove_selection();
                }
            }
            5 => self.command = "paste".into(),
            6 => self.move_to(self.before.rfind('\n').map_or(0, |n| n + 1)),
            7 => {
                self.move_to(self.before.len() + self.after.find('\n').unwrap_or(self.after.len()))
            }
            8 | 9 => self.undo_edit(i == 9),
            10 => {
                self.move_to(self.before.len() + self.after.len());
                self.editor.anchor = Some(0);
            }
            13 => self.move_to(
                self.before
                    .unicode_word_indices()
                    .next_back()
                    .map_or(0, |(i, _)| i),
            ),
            14 => self.move_to(
                self.before.len()
                    + self
                        .after
                        .unicode_word_indices()
                        .next()
                        .map_or(self.after.len(), |(i, w)| i + w.len()),
            ),
            15 => self.back(),
            _ => (),
        }
    }
}
