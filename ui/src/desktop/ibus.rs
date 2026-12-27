//! Private pipes to the Linux IBus panel. The service only supplies events
//! from this keyboard, never the active application's surrounding text.
use super::*;
use serde::Deserialize;
use std::io::{self, BufRead, Write};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Event {
    Pointer(i32, u8, f32, f32),
    Paste(String),
    Frame,
    Reset,
    Edited,
}

pub fn run() {
    let file = settings_file();
    let mut app = App::new(&load(&file));
    app.external_editor();
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(event) = serde_json::from_str(&line) else {
            break;
        };
        match event {
            Event::Pointer(id, phase, x, y) => app.pointer(id, phase, x, y, now()),
            Event::Paste(text) => app.paste(&text),
            Event::Edited => app.context("", ""),
            Event::Reset => {
                save(&mut app, &file);
                app = App::new(&load(&file));
                app.external_editor();
            }
            Event::Frame => {
                let mut frame = app.frame(now());
                if let Some(file) = &frame.file {
                    transfer(&mut app, file);
                    frame = app.frame(now());
                }
                if !frame.active {
                    save(&mut app, &file);
                }
                if serde_json::to_writer(&mut out, &frame).is_err()
                    || writeln!(out).is_err()
                    || out.flush().is_err()
                {
                    break;
                }
            }
        }
    }
    save(&mut app, &file);
}
