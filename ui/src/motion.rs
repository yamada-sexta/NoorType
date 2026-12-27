use super::*;
use std::f32::consts::TAU;

impl View {
    pub(super) fn shimmer(now: f64, distance: f32) -> Color {
        let angle = (now * 3.4).rem_euclid(f64::from(TAU)) as f32 + distance * 0.014;
        let channel = |offset: f32| 0.6 + 0.4 * (angle + offset).cos();
        Color::new(channel(0.), channel(2.1), channel(4.2), 1.)
    }

    // Sample the rounded perimeter, bend it with the same map used to
    // straighten touches, then pull nearby vertices towards active fingers.
    pub(super) fn surface(&mut self, app: &App, r: Rect, radius: f32, top: Color, bottom: Color) {
        let center = r.center();
        let arc = arc::Arc::new(app).and_then(|arc| arc.surface(center));
        let strength = app.settings.prefs.jiggle as f32 / 10.;
        let pulls = app.settings.motion
            && strength > 0.
            && app
                .fingers
                .values()
                .any(|f| matches!(f.key, Action::Letter(_)) && center.distance(f.point) < 100.);
        if self.skin.is_none() || app.page != Page::Letters || (arc.is_none() && !pulls) {
            self.gradient(r, radius, top, bottom);
            return;
        }
        let mut points = Vec::with_capacity(24);
        let radius = radius.min(r.width() / 2.).min(r.height() / 2.).max(0.);
        let corners = [
            Vec2::new(r.right() - radius, r.top() + radius),
            Vec2::new(r.right() - radius, r.bottom() - radius),
            Vec2::new(r.left() + radius, r.bottom() - radius),
            Vec2::new(r.left() + radius, r.top() + radius),
        ];
        for (n, corner) in corners.into_iter().enumerate() {
            for step in 0..=4 {
                let angle = (n as f32 - 1. + step as f32 / 4.) * TAU / 4.;
                let p = corner + Vec2::new(angle.cos(), angle.sin()) * radius;
                let mut point = arc.as_ref().map_or(p, |map| map(p));
                if pulls {
                    for f in app
                        .fingers
                        .values()
                        .filter(|f| matches!(f.key, Action::Letter(_)))
                    {
                        let d = f.point - point;
                        let amount = (1. - d.length() / 78.).max(0.);
                        point += d * (strength * 0.32 * amount * amount);
                    }
                }
                points.push([point.x, point.y]);
            }
        }
        self.draw.push(Draw::Mesh(
            r.left(),
            r.top(),
            r.width(),
            r.height(),
            radius,
            top.to_rgba_u32(),
            bottom.to_rgba_u32(),
            points,
        ));
    }

    pub(super) fn quick(&mut self, app: &App) {
        let Some(q) = &app.quick else { return };
        let t = if app.settings.motion {
            ((app.now - q.start) / 0.12).clamp(0., 1.) as f32
        } else {
            1.
        };
        let rise = Vec2::new(0., (1. - t).powi(2) * 38.);
        self.animating |= t < 1.;
        if q.cells.is_empty() {
            self.fill(q.empty, 8., self.side);
            self.text(q.empty, "No recent emoji", 18., self.fg);
        }
        for &(i, area) in &q.cells {
            let area = area.translated(rise);
            let selected = q.chosen == Some(i);
            self.fill(area, 5., if selected { self.accent } else { self.side });
            self.text(
                area,
                app.emoji[i],
                if selected { 35. } else { 27. },
                self.fg,
            );
        }
    }

    pub(super) fn emoji_slide(&mut self, app: &mut App) {
        let t = ((app.now - app.emoji_start) / 0.19).clamp(0., 1.) as f32;
        if t >= 1. || !app.settings.motion || !app.settings.prefs.blind {
            self.panel(app);
            return;
        }
        let targets = std::mem::take(&mut app.targets);
        app.page = Page::Letters;
        let mut behind = View::new(&app.settings);
        let skin = app.settings.skin();
        behind.apply(&skin);
        behind.background(rect(0., 0., WIDTH, HEIGHT), &skin);
        behind.keys(app);
        app.page = Page::Emoji;
        app.targets = targets;
        self.draw.extend(behind.draw);
        let start = self.draw.len();
        self.fill(rect(0., 0., WIDTH, HEIGHT), 0., self.bg);
        self.panel(app);
        let offset = -HEIGHT * (1. - t).powi(3);
        for item in &mut self.draw[start..] {
            match item {
                Draw::Mesh(_, y, _, _, _, _, _, points) => {
                    *y += offset;
                    for p in points {
                        p[1] += offset;
                    }
                }
                Draw::Icon(_, y, ..)
                | Draw::Box(_, y, ..)
                | Draw::Text(_, y, ..)
                | Draw::Gradient(_, y, ..) => *y += offset,
                Draw::Line(_, y, _, end, ..) => {
                    *y += offset;
                    *end += offset;
                }
            }
        }
        self.animating = true;
    }

    fn ring(&mut self, center: Vec2, r: f32, width: f32, color: Color) {
        for i in 0..24 {
            let at = |n: i32| {
                let a = n as f32 * TAU / 24.;
                center + Vec2::new(a.cos(), a.sin()) * r
            };
            self.line(at(i), at(i + 1), width, color);
        }
    }

    pub(super) fn effects(&mut self, app: &App) {
        if !app.settings.motion || app.secure {
            return;
        }
        let Some(s) = self.skin.clone() else { return };
        let rainbow = s[Part::Rainbow] != 0;
        let prefs = &app.settings.prefs;
        let hue = |distance: f32| Self::shimmer(app.now, distance);
        if prefs.curve != 0
            && let Some(word) = app.current.first()
        {
            let points: Vec<_> = word
                .to_lowercase()
                .chars()
                .filter_map(|c| {
                    app.bounds
                        .iter()
                        .find(|(a, _)| *a == Action::Letter(c))
                        .map(|(_, r)| app.projected(*r).center())
                })
                .take(40)
                .collect();
            let palette =
                [Part::Curve1, Part::Curve2, Part::Curve3, Part::Curve4].map(|p| s.color(p));
            for (i, pair) in points.windows(2).enumerate() {
                let [a, b] = [pair[0], pair[1]];
                let start = if i == 0 { a } else { points[i - 1] };
                let end = points.get(i + 2).copied().unwrap_or(b);
                let mut last = a;
                let color = |t: f32| {
                    if rainbow {
                        hue((i as f32 + t) * 67.)
                    } else if prefs.curve == 1 {
                        palette[i % 4].lerp(palette[(i + 1) % 4], t)
                    } else {
                        s.color(Part::Touch)
                    }
                };
                if a.distance(b) < 1. {
                    self.ring(a, 9., 3., color(0.).alpha_multiply(0.65));
                    continue;
                }
                // A cubic segment with a shared tangent at each letter.
                for step in 1..=8 {
                    let t = step as f32 / 8.;
                    let u = 1. - t;
                    let p = a * (u * u * u)
                        + (a + (b - start) * (1. / 6.)) * (3. * u * u * t)
                        + (b - (end - a) * (1. / 6.)) * (3. * u * t * t)
                        + b * (t * t * t);
                    let c = color(t);
                    if rainbow {
                        self.line(last, p, 12., c.alpha_multiply(0.16));
                    }
                    self.line(
                        last,
                        p,
                        if prefs.curve == 3 { 1.5 } else { 4. },
                        c.alpha_multiply(0.64),
                    );
                    last = p;
                }
            }
        }
        let mut last = BTreeMap::new();
        for m in &app.trail {
            let age = ((app.now - m.time) / 0.32).clamp(0., 1.) as f32;
            let c = if rainbow {
                hue(m.point.x + m.point.y)
            } else {
                s.color(Part::Touch)
            };
            if let Some(p) = last.insert(m.id, m.point) {
                self.line(p, m.point, 8. * (1. - age), c.alpha_multiply(1. - age));
            }
            if m.end {
                last.remove(&m.id);
                self.ring(m.point, 10. + age * 32., 2., c.alpha_multiply(1. - age));
                if rainbow {
                    for n in 0..10 {
                        let a = n as f32 * TAU / 10.;
                        let dir = Vec2::new(a.cos(), a.sin());
                        let start = m.point + dir * (10. + age * 48.);
                        self.line(
                            start,
                            start + dir * (12. * (1. - age)),
                            2.,
                            hue(a * 60.).alpha_multiply(1. - age),
                        );
                    }
                }
            }
        }
        if prefs.disc {
            for f in app
                .fingers
                .values()
                .filter(|f| matches!(f.key, Action::Letter(_)))
            {
                let p = f.point;
                let color = if rainbow {
                    hue(p.x + p.y)
                } else {
                    s.color(Part::Touch)
                };
                self.fill(
                    rect(p.x - 18., p.y - 18., 36., 36.),
                    18.,
                    s.color(Part::Disc).alpha_multiply(0.67),
                );
                self.ring(p, 18., 2.5, color);
            }
        }
    }
}
