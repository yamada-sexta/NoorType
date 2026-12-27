use super::*;
use noortype_engine::{
    accents::{Flick, top_row_symbols},
    keyboard::Touch,
    math::vec2,
};
use nori::input::{ControlEvent, Dispatch};

fn symbols(c: char) -> &'static str {
    "qwertyuiop".find(c).map(top_row_symbols).unwrap_or("")
}

impl App {
    pub fn cancel(&mut self) {
        for id in self.fingers.keys() {
            self.recording.cancel(*id);
            self.kb.composer.engine.cancel(*id);
        }
        self.quick = None;
        self.fingers.clear();
        self.choices.clear();
        self.kb.backspace(Touch::Cancel, vec2(0., 0.), 54.);
        self.trail.clear();
    }

    /// Coordinates in logical keyboard units. Time is in seconds.
    pub fn pointer(&mut self, id: i32, phase: u8, x: f32, y: f32, now: f64) {
        if !x.is_finite() || !y.is_finite() || !now.is_finite() {
            return;
        }
        // Coalesced positions can arrive after a newer animation frame.
        self.now = now;
        let p = Vec2::new(x.clamp(-WIDTH, WIDTH * 2.), y.clamp(-HEIGHT, HEIGHT * 2.));
        let pos = vec2(p.x, p.y);
        let touch = match phase {
            0 => Touch::Down,
            1 => Touch::Move,
            2 => Touch::Up,
            _ => Touch::Cancel,
        };
        if let Some(q) = &self.quick {
            if id == q.id {
                if touch == Touch::Cancel {
                    self.quick = None;
                } else {
                    self.quick_move(p, touch == Touch::Up);
                }
            }
            return;
        }
        if touch == Touch::Down {
            let mut dispatch = Dispatcher::default();
            dispatch.dispatch(ControlEvent::Press(p), &self.targets);
            let Some(key) = dispatch.captured() else {
                return;
            };
            self.fingers.insert(
                id,
                Finger {
                    dispatch,
                    dimensions: self.settings.size(),
                    key,
                    start: p,
                    point: p,
                    time: self.now,
                    dragged: false,
                    choosing: false,
                    held: false,
                },
            );
            if key != Action::Erase {
                self.deleted.clear();
            }
        }
        let Some(mut f) = self.fingers.remove(&id) else {
            return;
        };
        if touch == Touch::Cancel {
            self.recording.cancel(id);
            self.kb.composer.engine.cancel(id);
            if f.choosing {
                self.choices.clear();
            }
            if f.key == Action::Erase {
                self.kb.backspace(touch, pos, 54.);
            }
            return;
        }
        let delta = p - f.start;
        f.point = p;
        let moved = delta.length() > 14.;
        let up = touch == Touch::Up;
        let down = touch == Touch::Down;
        if self.settings.motion
            && self.settings.prefs.trail
            && !self.secure
            && matches!(f.key, Action::Letter(_))
        {
            self.trail.push(Mark {
                id,
                point: p,
                time: self.now,
                end: up,
            });
        }
        match f.key {
            Action::Tune(channel) => self.tune(channel, p.x),
            Action::Drag(h) if !matches!(h, Handle::Reset | Handle::Shape(_)) => {
                if !down {
                    self.resize(h, f.dimensions, f.start, p);
                }
            }
            Action::Style(StyleAction::Channel(index)) => self.channel(index, p.x),
            Action::Letter(c) if !self.secure && !self.search => {
                let pos = self.straight(p);
                if down {
                    if self.kb.starts_new_word(pos, self.now) {
                        self.settle();
                    } else if self.kb.first_word_done(pos, self.now) {
                        self.predict();
                        self.settle();
                        self.predict();
                    }
                }
                let vertical = delta.y.abs() > delta.x.abs() * 1.4;
                if !f.choosing && !f.dragged && vertical && moved && self.fingers.is_empty() {
                    let digit = delta.y < 0. && !symbols(c).is_empty();
                    let mark = if self.settings.flicks && delta.y > 0. {
                        match c {
                            'b' | 'n' | 'm' => ".",
                            'c' | 'v' => ",",
                            _ => "",
                        }
                    } else {
                        ""
                    };
                    if digit || !mark.is_empty() {
                        let direction = if digit { Flick::Up } else { Flick::Down };
                        self.choices = self.kb.start_flick(
                            self.straight(f.start),
                            direction,
                            Some(c),
                            if digit { symbols(c) } else { mark },
                            pos,
                        );
                        f.choosing = true;
                    } else if c == 'x' && delta.y > 0. && self.settings.prefs.emojify {
                        self.kb.composer.engine.cancel(id);
                        self.settle();
                        if let Some(w) = self.history.first() {
                            self.query = self.before[w.range.clone()].to_lowercase();
                            self.replace_emoji = true;
                            self.open(Page::Emoji);
                        }
                        return;
                    }
                }
                if f.choosing {
                    self.recording.cancel(id);
                    self.choice = self.kb.move_choice(pos);
                    if up {
                        let chosen = self.choice.and_then(|i| self.choices.get(i)).copied();
                        let extra = self.kb.finish_choice(id, self.now);
                        if self.peck {
                            self.kb.composer.engine.clear();
                            if let Some(c) = chosen {
                                self.type_char(c);
                            }
                        } else if let Some(c) = extra {
                            self.type_char(c);
                        } else {
                            self.predict();
                        }
                        self.choices.clear();
                    }
                } else {
                    f.dragged |= delta.length() > 25.;
                    if self.peck && f.dragged {
                        self.peck = false;
                        self.settings.prefs.peck = false;
                        self.dirty = true;
                        self.kb.composer.options.auto_capitals = self.auto_caps();
                        self.kb.composer.options.curly_quotes = self.settings.prefs.curly;
                    }
                    if self.peck && up {
                        self.kb.composer.engine.cancel(id);
                        self.type_char(c);
                    } else {
                        if self.recording() {
                            self.recording.point(id, phase, pos.x, pos.y, self.now);
                        }
                        self.kb.touch(touch, id, pos, self.now);
                        if up {
                            if self.kb.composer.engine.started_new_word() {
                                self.predict();
                                self.settle();
                            }
                            self.predict();
                        }
                    }
                }
                if up {
                    self.last_up = self.now;
                    if self.current.is_empty() && !self.kb.composer.engine.is_touching() {
                        self.kb.composer.engine.clear();
                    }
                }
            }
            Action::Type('.') if f.choosing => {
                self.choice = self.kb.move_choice(pos);
                if up {
                    if let Some(c) = self.kb.finish_choice(id, self.now) {
                        self.type_char(c);
                    }
                    self.choices.clear();
                }
            }
            Action::Erase => {
                if self.settings.flicks
                    && !f.dragged
                    && delta.y.abs() > 27.
                    && delta.y.abs() > delta.x.abs()
                {
                    self.kb.backspace(Touch::Cancel, pos, 54.);
                    self.type_char(if delta.y < 0. { '?' } else { '!' });
                    return;
                }
                f.dragged |= delta.x.abs() > 18.;
                for action in self.kb.backspace(touch, pos, 54.) {
                    self.erase(action);
                }
            }
            Action::Space if !self.secure => {
                if down {
                    self.kb.start_cursor(pos, 54., 54.);
                } else if moved || f.dragged {
                    f.dragged = true;
                    for step in self.kb.move_cursor(pos) {
                        self.cursor(step);
                    }
                } else if up && !f.held {
                    self.type_char(' ');
                }
            }
            Action::Bar(i) if up && !f.held => {
                if delta.y.abs() > 14. {
                    self.word_menu(i, false);
                    let index = if delta.y < 0. { 1 } else { 2 };
                    if self.page == Page::Choices {
                        self.activate(Action::Pick(index));
                    }
                } else if self.settings.compact {
                    self.type_char(' ');
                } else {
                    self.word_menu(i, false);
                }
            }
            Action::Open(Page::Symbols) if moved && !self.secure => {
                if delta.y.abs() > 18. || delta.x > 22. {
                    self.settle();
                    if delta.y < -18. {
                        self.quick(id, f.start);
                        self.quick_move(p, up);
                    } else {
                        self.open(Page::Emoji);
                    }
                    return;
                }
            }
            Action::Shift if up && delta.y > 24. && self.settings.flicks => self.type_char('!'),
            Action::Enter if up && delta.y.abs() > 22. && self.settings.flicks => {
                if delta.y < 0. {
                    self.type_char('?');
                } else {
                    self.open(Page::Menu);
                }
            }
            _ if up && !f.held => {
                if let Dispatch::Activate(action) =
                    f.dispatch.dispatch(ControlEvent::Release(p), &self.targets)
                {
                    self.activate(action);
                }
            }
            _ => (),
        }
        if !up {
            self.fingers.insert(id, f);
        }
    }

    fn hold(&mut self) {
        if self.secure || self.search || self.fingers.len() != 1 {
            return;
        }
        let (&id, f) = self.fingers.first_key_value().unwrap();
        if f.choosing
            || f.held
            || f.dragged
            || f.point.distance(f.start) > 14.
            || self.now - f.time < self.settings.prefs.hold as f64 / 1000.
        {
            return;
        }
        let key = f.key;
        let pos = self.straight(f.point);
        let f = self.fingers.get_mut(&id).unwrap();
        f.held = true;
        match key {
            Action::Letter(c) => {
                self.choices = self.kb.start_choices(id, c, symbols(c));
                self.choice = self.kb.move_choice(pos);
                f.choosing = !self.choices.is_empty();
            }
            Action::Type('.') => {
                let marks = if self.settings.compact {
                    ".?!,'\"-:;@"
                } else {
                    ".?!'\"-:;@"
                };
                let center = vec2(f.start.x, f.start.y);
                self.choices = self.kb.start_flick(center, Flick::Up, None, marks, center);
                self.choice = self.kb.move_choice(center);
                f.choosing = !self.choices.is_empty();
            }
            Action::Bar(i) => self.word_menu(i, true),
            Action::Space | Action::Enter => self.activate(Action::Open(Page::Menu)),
            _ => f.held = false,
        }
    }

    pub fn frame(&mut self, now: f64) -> Frame {
        self.now = self.now.max(now);
        let elapsed = (self.now - self.last_frame).clamp(0., 0.1);
        self.last_frame = self.now;
        self.kb.frame(self.now);
        self.hold();
        for action in self.kb.backspace_frame(elapsed) {
            self.erase(action);
        }
        if !self.current.is_empty()
            && self.settings.space
            && !self.kb.composer.engine.is_touching()
            && self.now - self.last_up >= f64::from(self.settings.pause_ms()) / 1000.
        {
            self.settle();
        }
        self.trail.retain(|p| self.now - p.time < 0.32);
        self.times.retain(|t| self.now - *t < 60.);
        let (draw, animating) = self.paint();
        Frame {
            draw,
            active: animating
                || !self.fingers.is_empty()
                || !self.trail.is_empty()
                || (!self.current.is_empty() && self.settings.space),
            height: self.height(),
            before: self.visible(),
            after: self.after.clone(),
            file: self.file.take(),
            command: std::mem::take(&mut self.command),
            copy: self.editor.copy.take(),
            anchor: self.selection_utf16(),
            dark: self.dark(),
            private: self.normal.is_some(),
            haptics: self.settings.haptics,
            sound: self.settings.prefs.sound,
            ticks: self.settings.prefs.ticks,
            strength: self.settings.prefs.strength,
            round: self.settings.prefs.round,
        }
    }
}
