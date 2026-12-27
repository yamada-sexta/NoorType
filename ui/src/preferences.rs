use super::*;

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub hold: u32,
    pub pause: Option<u32>,
    pub field_caps: bool,
    pub curly: bool,
    pub phrases: bool,
    pub list: bool,
    pub period: bool,
    pub emojify: bool,
    pub borders: bool,
    pub hints: bool,
    pub round: bool,
    pub trail: bool,
    pub disc: bool,
    pub blind: bool,
    pub jiggle: u32,
    pub light: u32,
    pub sink: u32,
    pub curve: usize,
    pub sound: bool,
    pub ticks: bool,
    pub strength: usize,
    pub peck: bool,
    pub clipboard: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            hold: 340,
            pause: None,
            field_caps: false,
            curly: true,
            phrases: true,
            list: false,
            period: true,
            emojify: true,
            borders: true,
            hints: true,
            round: true,
            trail: true,
            disc: true,
            blind: true,
            jiggle: 3,
            light: 60,
            sink: 0,
            curve: 1,
            sound: false,
            ticks: false,
            strength: 0,
            peck: false,
            clipboard: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Preference {
    Curly,
    Phrases,
    Period,
    Emojify,
    Borders,
    Hints,
    Round,
    Trail,
    Disc,
    Blind,
    Curve,
    Sound,
    Ticks,
    Clipboard,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Slider {
    Pause,
    Hold,
    Jiggle,
    Light,
    Sink,
}

impl Slider {
    pub(crate) fn labels(self, s: &Settings) -> (&'static str, u32, u32, u32, u32) {
        let p = &s.prefs;
        match self {
            Self::Pause => ("Pause", s.pause_ms(), 50, 500, 10),
            Self::Hold => ("Hold", p.hold, 200, 800, 20),
            Self::Jiggle => ("Jiggle", p.jiggle, 0, 10, 1),
            Self::Light => ("Light", p.light, 0, 100, 5),
            Self::Sink => ("Sink", p.sink, 0, 100, 5),
        }
    }
}

impl Settings {
    pub(crate) fn pause_ms(&self) -> u32 {
        self.prefs.pause.unwrap_or(PAUSES[self.pause])
    }
    pub(crate) fn choices(&self) -> Vec<(Action, String, bool)> {
        use Preference::*;
        let p = &self.prefs;
        let mut out = vec![];
        for (key, name, on) in [
            (Curly, "Curly quotes", p.curly),
            (Phrases, "Phrases", p.phrases),
            (Period, "Compact dot", p.period),
            (Emojify, "Emojify", p.emojify),
            (Borders, "Key faces", p.borders),
            (Hints, "Hints", p.hints),
            (Round, "Round font", p.round),
            (Trail, "Trail", p.trail),
            (Disc, "Finger disc", p.disc),
            (Blind, "Slide emoji", p.blind),
            (Clipboard, "Clips", p.clipboard),
            (Sound, "Key sound", p.sound),
            (Ticks, "Ticks", p.ticks),
        ] {
            if !cfg!(any(target_os = "android", target_arch = "wasm32"))
                && matches!(key, Sound | Ticks)
            {
                continue;
            }
            out.push((
                Action::Preference(key),
                format!("{name}  {}", if on { "on" } else { "off" }),
                on,
            ));
        }
        out.push((
            Action::Preference(Curve),
            format!("Curve  {}", ["off", "color", "plain", "thin"][p.curve]),
            p.curve != 0,
        ));
        out
    }
}

impl App {
    pub(crate) fn preference(&mut self, key: Preference) {
        use Preference::*;
        let p = &mut self.settings.prefs;
        match key {
            Curly => p.curly = !p.curly,
            Phrases => p.phrases = !p.phrases,
            Period => p.period = !p.period,
            Emojify => p.emojify = !p.emojify,
            Borders => p.borders = !p.borders,
            Hints => p.hints = !p.hints,
            Round => p.round = !p.round,
            Trail => p.trail = !p.trail,
            Disc => p.disc = !p.disc,
            Blind => p.blind = !p.blind,
            Curve => p.curve = (p.curve + 1) % 4,
            Sound => p.sound = !p.sound,
            Ticks => p.ticks = !p.ticks,
            Clipboard => {
                p.clipboard = !p.clipboard;
                if !p.clipboard {
                    self.clips.clear();
                }
            }
        }
        self.configure();
        self.dirty = true;
    }

    pub(crate) fn tune(&mut self, channel: Slider, x: f32) {
        let (_, _, low, high, step) = channel.labels(&self.settings);
        let steps = (high - low) / step;
        let value = low + (steps as f32 * ((x - 160.) / 352.).clamp(0., 1.)).round() as u32 * step;
        let p = &mut self.settings.prefs;
        match channel {
            Slider::Pause => p.pause = Some(value),
            Slider::Hold => p.hold = value,
            Slider::Jiggle => p.jiggle = value,
            Slider::Light => p.light = value,
            Slider::Sink => p.sink = value,
        }
        self.configure();
        self.dirty = true;
    }

    pub(crate) fn auto_caps(&self) -> bool {
        self.settings.caps && (!self.settings.prefs.field_caps || self.field_caps)
    }
}
