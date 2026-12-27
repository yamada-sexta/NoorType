//! Quick choices belong to the finger that opened them. No click is
//! synthesized on release, including when a host cancels an active pointer.
use super::*;

pub(crate) struct Quick {
    pub id: i32,
    pub start: f64,
    pub cells: Vec<(usize, Rect)>,
    pub chosen: Option<usize>,
    pub empty: Rect,
}

impl App {
    pub(crate) fn quick(&mut self, id: i32, at: Vec2) {
        let indices: Vec<_> = self
            .settings
            .recent
            .iter()
            .filter_map(|s| self.emoji.iter().position(|&g| g == s))
            .take(24)
            .collect();
        let h = self.settings.bottom() / 5.;
        let w = (WIDTH / 8.).min(h * 1.4);
        let count = if indices.is_empty() {
            8
        } else {
            indices.len().min(8)
        };
        let width = w * count as f32;
        let x = (at.x - width / 2.).clamp(0., WIDTH - width);
        let bottom = self.settings.bottom() - h;
        let cells = indices
            .into_iter()
            .enumerate()
            .map(|(n, i)| {
                (
                    i,
                    Rect::from_xywh(
                        x + (n % 8) as f32 * w,
                        bottom - (n / 8 + 1) as f32 * h,
                        w,
                        h,
                    ),
                )
            })
            .collect();
        self.quick = Some(Quick {
            id,
            start: self.now,
            cells,
            chosen: None,
            empty: Rect::from_xywh(x, bottom - h, width, h),
        });
    }

    pub(crate) fn quick_move(&mut self, point: Vec2, up: bool) {
        if let Some(q) = &mut self.quick {
            q.chosen = q
                .cells
                .iter()
                .find(|(_, r)| r.contains(point))
                .map(|(i, _)| *i);
            if up {
                let chosen = q.chosen;
                self.quick = None;
                if let Some(i) = chosen {
                    self.activate(Action::Emoji(i));
                }
            }
        }
    }
}
