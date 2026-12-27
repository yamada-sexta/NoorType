//! One-handed letter rows. The engine stays in the straight coordinate
//! system. Use the same thumb-relative transform for labels and hit testing.
use super::*;

#[derive(Clone, Copy)]
pub(crate) struct Arc {
    thumb: f32,
    span: f32,
    bend: f32,
    top: f32,
    row: f32,
}

impl Arc {
    pub(crate) fn new(app: &App) -> Option<Self> {
        if app.settings.size().bend == 0. || app.settings.shape() < 2 || app.page != Page::Letters {
            return None;
        }
        let first = app
            .bounds
            .iter()
            .find(|(k, _)| *k == Action::Letter('q'))?
            .1;
        Some(Self {
            thumb: if app.settings.shape() == 2 { 0. } else { WIDTH },
            top: first.top(),
            span: WIDTH * app.settings.size().hand,
            bend: 0.72 * app.settings.size().bend,
            row: first.height(),
        })
    }

    fn width(self, y: f32) -> f32 {
        let d = ((y - self.top) / (3. * self.row)).clamp(0., 1.);
        let spread = 0.05 * ((d - 0.25) * 4.).clamp(0., 1.) + 0.02 * ((d - 0.5) * 4.).clamp(0., 1.);
        1. + ((1. - 0.25 * d) * (1. + spread) - 1.) * self.bend / 0.72
    }

    fn drop(self, x: f32) -> f32 {
        self.row * ((x - self.thumb).abs() / self.span).min(1.).powf(2.3)
    }

    fn middle(self, p: Vec2) -> Vec2 {
        // Keep the bottom row straight and reserve room above it for the bend.
        let d = (p.y - self.top) / (3. * self.row);
        Vec2::new(
            self.thumb + (p.x - self.thumb) * self.width(p.y),
            p.y + self.bend * (self.drop(p.x) - self.row * d),
        )
    }

    pub(crate) fn surface(self, center: Vec2) -> Option<impl Fn(Vec2) -> Vec2> {
        let q = self.straight(center);
        if q.y < self.top || q.y >= self.top + 3. * self.row {
            return None;
        }
        let width = self.width(q.y);
        Some(move |p: Vec2| {
            let d = p - center;
            self.middle(q + Vec2::new(d.x / width, d.y / (1. - self.bend / 3.)))
        })
    }

    pub(crate) fn key(self, r: Rect) -> Rect {
        if r.center().y < self.top || r.center().y >= self.top + 3. * self.row {
            return r;
        }
        let size = Vec2::new(
            r.width() * self.width(r.center().y),
            r.height() * (1. - self.bend / 3.),
        );
        Rect::from_min_size(self.middle(r.center()) - size * 0.5, size)
    }

    pub(crate) fn straight(self, p: Vec2) -> Vec2 {
        let mut q = p;
        for _ in 0..12 {
            q.y = self.top + (p.y - self.top - self.bend * self.drop(q.x)) / (1. - self.bend / 3.);
            q.x = self.thumb + (p.x - self.thumb) / self.width(q.y);
        }
        q
    }
}

impl App {
    pub(crate) fn straight(&self, p: Vec2) -> noortype_engine::math::Vec2 {
        let q = Arc::new(self).map_or(p, |arc| arc.straight(p));
        noortype_engine::math::vec2(q.x, q.y)
    }
    pub(crate) fn projected(&self, r: Rect) -> Rect {
        Arc::new(self).map_or(r, |arc| arc.key(r))
    }
}
