//! Keyboard size and placement are independent for the two orientations.
//! Heights are measured relative to the host's default keyboard height.
use super::*;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub(crate) struct Dimensions {
    pub hand: f32,
    pub gap: f32,
    pub scale: Option<f32>,
    pub lift: f32,
    pub bend: f32,
    pub bar: f32,
}

impl Default for Dimensions {
    fn default() -> Self {
        Self {
            hand: 0.76,
            gap: 0.2,
            scale: None,
            lift: 0.,
            bend: 1.,
            bar: 1.,
        }
    }
}

impl Dimensions {
    pub fn constrain(&mut self, wide: bool) {
        self.hand = self.hand.clamp(0.5, 0.95);
        self.gap = self.gap.clamp(0.06, if wide { 0.6 } else { 0.4 });
        self.scale = self.scale.map(|v| v.clamp(0.6, 1.4));
        self.lift = self.lift.clamp(0., 0.38);
        self.bend = self.bend.clamp(0., 1.2);
        self.bar = self.bar.clamp(0.7, 1.35);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Handle {
    Top,
    Bottom,
    Left,
    Right,
    Side,
    Bend,
    Bar,
    Reset,
    Shape(usize),
}

impl Settings {
    pub(crate) fn size(&self) -> Dimensions {
        self.dimensions[self.landscape as usize]
    }
    pub(crate) fn bottom(&self) -> f32 {
        let d = self.size();
        let h = d.scale.unwrap_or(SCALES[self.height()]);
        HEIGHT * h / (h + d.lift)
    }
    pub(crate) fn bar_height(&self) -> f32 {
        self.bottom() * 0.2 * self.size().bar
    }
}

impl App {
    pub(crate) fn resize(&mut self, handle: Handle, from: Dimensions, start: Vec2, point: Vec2) {
        use Handle::*;
        let scale = from.scale.unwrap_or(SCALES[self.settings.height()]);
        let dy = ((HEIGHT - point.y) * self.height() - (HEIGHT - start.y) * (scale + from.lift))
            / HEIGHT;
        let dx = (point.x - start.x) / WIDTH;
        let wide = self.settings.landscape;
        let shape = if wide {
            &mut self.settings.wide_shape
        } else {
            &mut self.settings.shape
        };
        let mut size = from;
        match handle {
            Top => size.scale = Some(scale + dy),
            Bottom => size.lift += dy,
            Left => size.gap -= dx * 2.,
            Right => size.gap += dx * 2.,
            Side => size.hand += if *shape == 2 { dx } else { -dx },
            Bend => size.bend += dx * 2.,
            Bar => size.bar += dx * 2.,
            Shape(i) => *shape = i,
            Reset => {
                *shape = 0;
                size = Dimensions::default();
                size.scale = Some(1.);
            }
        }
        size.constrain(wide);
        self.settings.dimensions[wide as usize] = size;
        self.geometry();
        self.dirty = true;
    }
}
