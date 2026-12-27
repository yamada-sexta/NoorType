use super::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct KeyboardView(App);

#[wasm_bindgen]
impl KeyboardView {
    #[wasm_bindgen(constructor)]
    pub fn new(saved: &str) -> Self {
        Self(App::new(saved))
    }
    pub fn pointer(&mut self, id: i32, phase: u8, x: f32, y: f32, time: f64) {
        self.0.pointer(id, phase, x, y, time);
    }
    pub fn frame(&mut self, time: f64) -> String {
        serde_json::to_string(&self.0.frame(time)).unwrap()
    }
    pub fn context(&mut self, before: &str, after: &str) {
        self.0.context(before, after);
    }
    pub fn select(&mut self, before: &str, after: &str, anchor: usize) {
        self.0.select(before, after, anchor);
    }
    pub fn paste(&mut self, text: &str) {
        self.0.paste(text);
    }
    pub fn export_file(&self, kind: &str) -> Option<String> {
        self.0.export(match kind {
            "words" => Document::Words,
            "theme" => Document::Theme,
            "swipes" => Document::Swipes,
            _ => return None,
        })
    }
    pub fn import_file(&mut self, kind: &str, data: &str) -> bool {
        match kind {
            "theme" => self.0.import(Document::Theme, data),
            "words" => self.0.import(Document::Words, data),
            _ => false,
        }
    }
    pub fn file_failed(&mut self) {
        self.0.file_failed();
    }
    pub fn save(&mut self) -> Option<String> {
        self.0.dirty().then(|| self.0.save())
    }
    pub fn system_dark(&mut self, dark: bool) {
        self.0.system_dark(dark);
    }
    pub fn landscape(&mut self, wide: bool) {
        self.0.landscape(wide);
    }
    pub fn cancel(&mut self) {
        self.0.cancel();
    }
}
