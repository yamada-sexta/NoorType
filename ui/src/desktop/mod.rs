#[cfg(target_os = "linux")]
mod ibus;
mod painter;
use arboard::Clipboard;
use directories::ProjectDirs;
use noortype::{App, HEIGHT, MAX_IMPORT, Transfer, WIDTH};
use softbuffer::{Context, Surface};
use std::{
    fs,
    num::NonZeroU32,
    path::PathBuf,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{ElementState, MouseButton, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, ModifiersState, NamedKey},
    window::{Window, WindowId},
};

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

struct Host {
    app: App,
    file: Option<PathBuf>,
    painter: painter::Painter,
    window: Option<Rc<Window>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    mouse: PhysicalPosition<f64>,
    down: bool,
    modifiers: ModifiersState,
    clipboard: Option<Clipboard>,
    size: [f32; 2],
    top: f32,
}

fn save(app: &mut App, file: &Option<PathBuf>) {
    if app.dirty()
        && let Some(path) = file
    {
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        if fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| fs::write(&tmp, app.save()))
            .and_then(|_| fs::rename(tmp, path))
            .is_err()
        {
            eprintln!("Could not save keyboard settings");
        }
    }
}

fn transfer(app: &mut App, file: &Transfer) {
    use std::io::Read;
    let dialog = rfd::FileDialog::new().add_filter("NoorType", &["txt", "tsv"]);
    if file.export {
        if let Some(text) = app.export(file.kind)
            && let Some(path) = dialog.set_file_name(file.kind.name()).save_file()
            && fs::write(path, text).is_err()
        {
            app.file_failed();
        }
    } else if let Some(path) = dialog.pick_file() {
        let mut text = String::new();
        if fs::File::open(path)
            .and_then(|f| f.take(MAX_IMPORT as u64 + 1).read_to_string(&mut text))
            .is_ok()
        {
            app.import(file.kind, &text);
        } else {
            app.file_failed();
        }
    }
}

impl Host {
    fn paste(&mut self) {
        if let Some(clipboard) = &mut self.clipboard
            && let Ok(text) = clipboard.get_text()
        {
            self.app.paste(&text);
        }
    }

    fn draw(&mut self) {
        let size = self.window.as_ref().unwrap().inner_size();
        self.app
            .system_dark(self.window.as_ref().unwrap().theme() == Some(winit::window::Theme::Dark));
        self.app.landscape(size.width > size.height);
        let frame = self.app.frame(now());
        if let Some(file) = &frame.file {
            transfer(&mut self.app, file);
        }
        match frame.command.as_str() {
            "copy" => {
                if let (Some(clipboard), Some(text)) = (&mut self.clipboard, &frame.copy) {
                    let _ = clipboard.set_text(text);
                }
            }
            "paste" => self.paste(),
            _ => {}
        }
        if !frame.active {
            save(&mut self.app, &self.file);
        }
        let window = self.window.as_ref().unwrap();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        let surface = self.surface.as_mut().unwrap();
        if surface.resize(w, h).is_err() {
            return;
        }
        let Ok(mut buf) = surface.buffer_mut() else {
            return;
        };
        self.size = [size.width as f32, size.height as f32];
        self.top = self.size[1] - (self.size[0] * 0.5 * frame.height).min(self.size[1] * 0.76);
        self.painter
            .render(&frame, size.width, size.height, self.top, &mut buf);
        let _ = buf.present();
        if frame.active || frame.file.is_some() || frame.command == "paste" {
            window.request_redraw();
        }
    }

    fn point(&mut self, id: i32, phase: u8, p: PhysicalPosition<f64>) {
        if phase == 0 && (p.y as f32) < self.top {
            return;
        }
        let x = p.x as f32 * WIDTH / self.size[0];
        let y = (p.y as f32 - self.top) * HEIGHT / (self.size[1] - self.top);
        self.app.pointer(id, phase, x, y, now());
    }
}

impl ApplicationHandler for Host {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let window = Rc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title("NoorType™")
                    .with_inner_size(LogicalSize::new(760, 620))
                    .with_min_inner_size(LogicalSize::new(320, 240)),
            )
            .unwrap(),
        );
        let context = Context::new(window.clone()).unwrap();
        self.surface = Some(Surface::new(&context, window.clone()).unwrap());
        self.window = Some(window);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                save(&mut self.app, &self.file);
                el.exit();
                return;
            }
            WindowEvent::RedrawRequested => {
                self.draw();
                return;
            }
            WindowEvent::Focused(false) => {
                self.down = false;
                self.app.cancel();
                save(&mut self.app, &self.file);
            }
            WindowEvent::Resized(_) => self.app.cancel(),
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = position;
                if self.down {
                    self.point(-1, 1, position);
                } else {
                    return;
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                self.down = state == ElementState::Pressed;
                self.point(-1, if self.down { 0 } else { 2 }, self.mouse);
            }
            WindowEvent::Touch(t) => {
                let phase = match t.phase {
                    TouchPhase::Started => 0,
                    TouchPhase::Moved => 1,
                    TouchPhase::Ended => 2,
                    TouchPhase::Cancelled => 3,
                };
                self.point(t.id as i32, phase, t.location);
            }
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let shortcut = self.modifiers.control_key() || self.modifiers.super_key();
                match event.logical_key.as_ref() {
                    Key::Named(NamedKey::Backspace) => self.app.back(),
                    Key::Named(NamedKey::Enter) => self.app.insert("\n"),
                    Key::Named(NamedKey::Space) => self.app.insert(" "),
                    Key::Named(NamedKey::ArrowLeft) => self
                        .app
                        .navigate(if shortcut { 13 } else { 0 }, self.modifiers.shift_key()),
                    Key::Named(NamedKey::ArrowUp) => {
                        self.app.navigate(1, self.modifiers.shift_key())
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        self.app.navigate(2, self.modifiers.shift_key())
                    }
                    Key::Named(NamedKey::ArrowRight) => self
                        .app
                        .navigate(if shortcut { 14 } else { 3 }, self.modifiers.shift_key()),
                    Key::Character("c") if shortcut => self.app.edit(4),
                    Key::Character("x") if shortcut => self.app.edit(12),
                    Key::Character("a") if shortcut => self.app.edit(10),
                    Key::Character("z" | "Z") if shortcut => self
                        .app
                        .edit(if self.modifiers.shift_key() { 9 } else { 8 }),
                    Key::Character("y") if shortcut => self.app.edit(9),
                    Key::Named(NamedKey::Home) => self.app.navigate(6, self.modifiers.shift_key()),
                    Key::Named(NamedKey::End) => self.app.navigate(7, self.modifiers.shift_key()),
                    Key::Character("v") if shortcut => self.paste(),
                    Key::Character(s) if !shortcut => self.app.insert(s),
                    _ => return,
                }
            }
            _ => return,
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}

fn settings_file() -> Option<PathBuf> {
    ProjectDirs::from("com", "nqind", "NoorType")
        .map(|dir| dir.data_local_dir().join("settings.json"))
}
fn load(file: &Option<PathBuf>) -> String {
    file.as_ref()
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_default()
}

pub fn run() {
    #[cfg(target_os = "linux")]
    if std::env::args().nth(1).as_deref() == Some("--ibus") {
        return ibus::run();
    }
    let file = settings_file();
    let saved = load(&file);
    let mut host = Host {
        app: App::new(&saved),
        file,
        painter: painter::Painter::new(),
        window: None,
        surface: None,
        down: false,
        mouse: PhysicalPosition::default(),
        modifiers: ModifiersState::default(),
        clipboard: Clipboard::new().ok(),
        size: [1., 1.],
        top: 0.,
    };
    EventLoop::new().unwrap().run_app(&mut host).unwrap();
}
