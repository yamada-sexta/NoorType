//! The IME and the preview are UI-thread views. Keep their engines separate.
use super::*;
use jni::{
    JNIEnv,
    objects::{JClass, JString},
    sys::jstring,
};
use std::{
    cell::RefCell,
    panic::{AssertUnwindSafe, catch_unwind},
};

thread_local! {
    static VIEWS:RefCell<BTreeMap<i32,App>>=const {RefCell::new(BTreeMap::new())};
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_nqind_noortype_NoriView_event(
    mut env: JNIEnv,
    _class: JClass,
    handle: i32,
    op: i32,
    id: i32,
    x: f32,
    y: f32,
    now: f64,
    left: JString,
    right: JString,
) -> jstring {
    let result = catch_unwind(AssertUnwindSafe(|| -> jni::errors::Result<_> {
        let mut read =
            |s: &JString| -> jni::errors::Result<String> { Ok(env.get_string(s)?.into()) };
        VIEWS.with_borrow_mut(|views| {
            if op == 7 || op == 8 {
                let mut app = App::new(&read(&left)?);
                app.system_dark(id & 32 != 0);
                let kind = match id & 31 {
                    0 => Document::Words,
                    1 => Document::Swipes,
                    2 => Document::Theme,
                    _ => return Ok(None),
                };
                if op == 7 {
                    return Ok(app.export(kind));
                }
                return Ok(app.import(kind, &read(&right)?).then(|| app.save()));
            }
            if op == 0 {
                let mut app = App::new(&read(&left)?);
                app.external_editor();
                app.landscape(id & 16 != 0);
                app.system_dark(id & 32 != 0);
                app.secure = id & 1 != 0;
                app.field_caps = id & 64 != 0;
                app.configure();
                if app.secure || id & 2 != 0 {
                    app.private();
                    app.settings.compact = false;
                    app.settings.flicks = false;
                }
                if app.secure || id & 4 != 0 {
                    app.peck = true;
                    app.configure();
                }
                if id & 8 != 0 {
                    app.open(Page::Numbers);
                }
                views.insert(handle, app);
                return Ok(None);
            }
            if op == 1 {
                views.remove(&handle);
                return Ok(None);
            }
            let Some(app) = views.get_mut(&handle) else {
                return Ok(None);
            };
            app.now = now;
            match op {
                2 => return Ok(Some(serde_json::to_string(&app.frame(now)).unwrap())),
                3 if !app.secure => app.context(&read(&left)?, &read(&right)?),
                4 if app.dirty() => return Ok(Some(app.save())),
                5 if !app.secure && id == 0 => app.paste(&read(&left)?),
                5 if !app.secure => app.insert(&read(&left)?),
                6 => app.cancel(),
                9 => app.editor.selected = id != 0,
                10..=13 => app.pointer(id, (op - 10) as u8, x, y, now),
                _ => {}
            }
            Ok(None)
        })
    }));
    match result {
        Ok(Ok(Some(text))) => {
            if let Ok(out) = env.new_string(text) {
                return out.into_raw();
            }
        }
        Ok(Ok(None)) => return std::ptr::null_mut(),
        _ => {}
    }
    let _ = env.throw_new("java/lang/IllegalStateException", "NoorType view error");
    std::ptr::null_mut()
}

// Nori's Android input adapter links NativeActivity glue. This library is
// loaded by an IME and Activity through JNI, so neither starts a native loop.
#[unsafe(no_mangle)]
fn android_main(_app: android_activity::AndroidApp) {}
