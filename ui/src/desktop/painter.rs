use cosmic_text::{Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Wrap};
use noortype::{Draw, Frame, HEIGHT, WIDTH};
use tiny_skia::{FillRule, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(PartialEq)]
enum TextKind {
    Draft,
    Label,
    Icon,
}

pub struct Painter {
    fonts: FontSystem,
    symbols: FontSystem,
    symbol_cache: SwashCache,
    cache: SwashCache,
    round: bool,
    selection: Option<(cosmic_text::Cursor, cosmic_text::Cursor)>,
}

fn paint(c: u32) -> Paint<'static> {
    let mut p = Paint::default();
    let [r, g, b, a] = c.to_le_bytes();
    p.set_color_rgba8(r, g, b, a);
    p
}

impl Painter {
    pub fn new() -> Self {
        let mut fonts = FontSystem::new();
        fonts.db_mut().load_font_data(
            include_bytes!("../../../app/src/main/assets/font/quicksand.ttf").to_vec(),
        );
        // Private-use code points also occur in system emoji fonts. Never
        // substitute a system glyph or reuse its cache entry for an icon.
        let mut symbols = cosmic_text::fontdb::Database::new();
        symbols.load_font_data(
            include_bytes!("../../../app/src/main/assets/font/symbols.ttf").to_vec(),
        );
        Self {
            fonts,
            symbols: FontSystem::new_with_locale_and_db("en".into(), symbols),
            symbol_cache: SwashCache::new(),
            cache: SwashCache::new(),
            round: true,
            selection: None,
        }
    }

    fn text(
        &mut self,
        pix: &mut Pixmap,
        s: &str,
        bounds: [f32; 4],
        size: f32,
        c: u32,
        kind: TextKind,
    ) {
        let (fonts, cache) = if kind == TextKind::Icon {
            (&mut self.symbols, &mut self.symbol_cache)
        } else {
            (&mut self.fonts, &mut self.cache)
        };
        let center = kind != TextKind::Draft;
        let [x, y, w, h] = bounds;
        let size = size.max(1.);
        let mut buffer = Buffer::new(fonts, Metrics::new(size, size * 1.3));
        if center {
            buffer.set_wrap(fonts, Wrap::None);
        }
        buffer.set_size(fonts, Some(w.max(1.)), None);
        let attrs = Attrs::new()
            .weight(cosmic_text::Weight(if kind == TextKind::Icon {
                400
            } else {
                550
            }))
            .family(if kind == TextKind::Icon {
                Family::Name("NoorType Symbols")
            } else if self.round {
                Family::Name("Quicksand")
            } else {
                Family::SansSerif
            });
        buffer.set_text(fonts, s, &attrs, Shaping::Advanced);
        buffer.shape_until_scroll(fonts, false);
        let width = buffer.layout_runs().next().map_or(0., |r| r.line_w);
        let height = buffer.layout_runs().count() as f32 * size * 1.3;
        let left = if center { x - width * 0.5 } else { x };
        let top = if center {
            y - height * 0.5
        } else {
            y - (height - h).max(0.)
        };
        let [r, g, b, a] = c.to_le_bytes();
        if !center && let Some((a, b)) = self.selection {
            for run in buffer.layout_runs() {
                if let Some((offset, width)) = run.highlight(a, b) {
                    let y0 = top + run.line_top;
                    let y1 = y0 + run.line_height;
                    if y1 > y
                        && let Some(rect) = tiny_skia::Rect::from_xywh(
                            left + offset,
                            y0.max(y),
                            width,
                            y1 - y0.max(y),
                        )
                    {
                        pix.fill_rect(rect, &paint(0x8844af95), Transform::identity(), None);
                    }
                }
            }
        }
        let stride = pix.width() as usize;
        let pixels = pix.pixels_mut();
        buffer.draw(
            fonts,
            cache,
            Color::rgba(r, g, b, a),
            |dx, dy, _, _, color| {
                let px = left.round() as i32 + dx;
                let py = top.round() as i32 + dy;
                if px < 0
                    || px as usize >= stride
                    || py < 0
                    || (!center && (py as f32) < y)
                    || (center && (px as f32 - x).abs() > w / 2.)
                {
                    return;
                }
                let Some(dst) = pixels.get_mut(py as usize * stride + px as usize) else {
                    return;
                };
                let alpha = color.a() as u32;
                let mix = |old: u8, new: u8| {
                    ((old as u32 * (255 - alpha) + new as u32 * alpha) / 255) as u8
                };
                *dst = tiny_skia::PremultipliedColorU8::from_rgba(
                    mix(dst.red(), color.r()),
                    mix(dst.green(), color.g()),
                    mix(dst.blue(), color.b()),
                    255,
                )
                .unwrap();
            },
        );
    }

    pub fn render(&mut self, f: &Frame, w: u32, h: u32, top: f32, out: &mut [u32]) {
        self.round = f.round;
        let Some(mut pix) = Pixmap::new(w, h) else {
            return;
        };
        pix.fill(if f.dark {
            tiny_skia::Color::from_rgba8(24, 34, 47, 255)
        } else {
            tiny_skia::Color::WHITE
        });
        let sx = w as f32 / WIDTH;
        let sy = (h as f32 - top) / HEIGHT;
        let unit = sx.min(sy);
        let tr = Transform::from_row(sx, 0., 0., sy, 0., top);
        let empty = f.before.is_empty() && f.after.is_empty();
        self.selection = f.anchor.and_then(|n| {
            let caret = f.before.encode_utf16().count();
            if n == caret {
                return None;
            }
            let cursor = |n: usize| {
                let mut pos = cosmic_text::Cursor::new(0, 0);
                let mut count = 0;
                for c in f.before.chars().chain(f.after.chars()) {
                    if count >= n {
                        break;
                    }
                    count += c.len_utf16();
                    if c == '\n' {
                        pos.line += 1;
                        pos.index = 0;
                    } else {
                        pos.index += c.len_utf8();
                    }
                }
                pos
            };
            Some((cursor(caret.min(n)), cursor(caret.max(n))))
        });
        let text = if empty {
            "Tap or swipe a word…".into()
        } else if self.selection.is_some() {
            format!("{}{}", f.before, f.after)
        } else {
            format!("{}│{}", f.before, f.after)
        };
        let fg = if empty {
            0xff918779
        } else if f.dark {
            0xfffff6f0
        } else {
            0xff392812
        };
        self.text(
            &mut pix,
            &text,
            [
                16. * unit,
                13. * unit,
                w as f32 - 32. * unit,
                top - 26. * unit,
            ],
            21. * unit,
            fg,
            TextKind::Draft,
        );
        for d in &f.draw {
            match *d {
                Draw::Mesh(x, y, w, h, r, c, ..)
                | Draw::Box(x, y, w, h, r, c)
                | Draw::Gradient(x, y, w, h, r, c, _) => {
                    let mut path = PathBuilder::new();
                    if let Draw::Mesh(_, _, _, _, _, _, _, ref points) = *d {
                        path.move_to(points[0][0], points[0][1]);
                        for &[px, py] in &points[1..] {
                            path.line_to(px, py);
                        }
                    } else {
                        let r = r.min(h / 2.).min(w / 2.);
                        path.move_to(x + r, y);
                        path.line_to(x + w - r, y);
                        path.quad_to(x + w, y, x + w, y + r);
                        path.line_to(x + w, y + h - r);
                        path.quad_to(x + w, y + h, x + w - r, y + h);
                        path.line_to(x + r, y + h);
                        path.quad_to(x, y + h, x, y + h - r);
                        path.line_to(x, y + r);
                        path.quad_to(x, y, x + r, y);
                    }
                    path.close();
                    if let Some(p) = path.finish() {
                        let mut brush = paint(c);
                        if let Draw::Gradient(_, _, _, _, _, _, last)
                        | Draw::Mesh(_, _, _, _, _, _, last, _) = *d
                            && c != last
                        {
                            use tiny_skia::{GradientStop, LinearGradient, Point, SpreadMode};
                            let color = |c: u32| {
                                let [r, g, b, a] = c.to_le_bytes();
                                tiny_skia::Color::from_rgba8(r, g, b, a)
                            };
                            if let Some(shader) = LinearGradient::new(
                                Point::from_xy(x, y),
                                Point::from_xy(x, y + h),
                                vec![
                                    GradientStop::new(0., color(c)),
                                    GradientStop::new(1., color(last)),
                                ],
                                SpreadMode::Pad,
                                Transform::identity(),
                            ) {
                                brush.shader = shader;
                            }
                        }
                        pix.fill_path(&p, &brush, FillRule::Winding, tr, None);
                    }
                }
                Draw::Text(x, y, size, width, ref s, c) => self.text(
                    &mut pix,
                    s,
                    [x * sx, top + y * sy, width * sx, 0.],
                    size * unit,
                    c,
                    TextKind::Label,
                ),
                Draw::Icon(x, y, size, width, glyph, c) => self.text(
                    &mut pix,
                    &glyph.to_string(),
                    [x * sx, top + y * sy, width * sx, 0.],
                    size * unit,
                    c,
                    TextKind::Icon,
                ),
                Draw::Line(x, y, a, b, width, c) => {
                    let mut path = PathBuilder::new();
                    path.move_to(x, y);
                    path.line_to(a, b);
                    let stroke = Stroke {
                        width,
                        line_cap: LineCap::Round,
                        ..Default::default()
                    };
                    if let Some(p) = path.finish() {
                        pix.stroke_path(&p, &paint(c), &stroke, tr, None);
                    }
                }
            }
        }
        for (out, pixel) in out.iter_mut().zip(pix.pixels()) {
            *out = u32::from_be_bytes([0, pixel.red(), pixel.green(), pixel.blue()]);
        }
    }
}
