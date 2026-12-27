use super::*;
use resize::Handle::*;

impl View {
    pub(super) fn resize(&mut self, app: &mut App) {
        // Paint the actual layout but only expose the overlay's handles to input.
        let mut preview = Self::new(&app.settings);
        let skin = app.settings.skin();
        preview.apply(&skin);
        preview.background(rect(0., 0., WIDTH, HEIGHT), &skin);
        let targets = std::mem::take(&mut app.targets);
        app.page = Page::Letters;
        preview.keys(app);
        app.page = Page::Resize;
        app.targets = targets;
        self.draw.extend(preview.draw);
        self.fill(
            rect(0., 0., WIDTH, HEIGHT),
            0.,
            self.bg.alpha_multiply(0.64),
        );
        let d = app.settings.size();
        let shape = app.settings.shape();
        let height = app.height();
        let bottom = app.settings.bottom();
        let mut handle = |action: Handle, r: Rect, label: &str| {
            self.button(app, Action::Drag(action), r, label, 16., true)
        };
        handle(
            Top,
            rect(175., 1., 190., 43.),
            &format!("↕ Height  {:.0}%", (height - d.lift) * 100.),
        );
        handle(
            Bottom,
            rect(176., (bottom - 42.).min(226.), 188., 42.),
            &format!("↕ Lift  {:.0}%", 100. * d.lift),
        );
        if shape == 1 {
            let gap = WIDTH * d.gap;
            handle(Left, rect(WIDTH / 2. - gap / 2. - 45., 102., 51., 52.), "↔");
            handle(Right, rect(WIDTH / 2. + gap / 2. - 6., 102., 51., 52.), "↔");
        } else if shape > 1 {
            let x = if shape == 2 { d.hand } else { 1. - d.hand };
            handle(
                Side,
                rect((x * WIDTH - 40.).clamp(0., WIDTH - 80.), 101., 80., 49.),
                &format!("↔ {:.0}%", d.hand * 100.),
            );
            handle(
                Bend,
                rect(4., 213., 150., 49.),
                &format!("↔ Bend {:.0}%", d.bend * 100.),
            );
        }
        handle(
            Bar,
            rect(4., 1., 141., 43.),
            &format!("↔ Bar {:.0}%", d.bar * 100.),
        );
        for (i, name) in ["Full", "Split", "Left", "Right"].iter().enumerate() {
            self.button(
                app,
                Action::Drag(Shape(i)),
                rect(47. + 112. * i as f32, 50., 109., 45.),
                name,
                17.,
                i == shape,
            );
        }
        self.button(
            app,
            Action::Drag(Reset),
            rect(396., 1., 137., 42.),
            "Reset",
            17.,
            false,
        );
        self.button(
            app,
            Action::Open(Page::Letters),
            rect(392., 215., 141., 48.),
            "Done",
            18.,
            true,
        );
        if shape == 1 && d.gap > 0.15 {
            self.text(
                rect(184., 102., 172., 52.),
                &format!("{:.0}%", d.gap * 100.),
                19.,
                self.fg,
            );
        } else if shape == 0 {
            self.text(
                rect(163., 105., 214., 47.),
                "Drag the handles",
                17.,
                self.fg,
            );
        }
    }
}
