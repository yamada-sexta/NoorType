use super::*;

fn ready() -> App {
    let mut app = App::new("");
    app.frame(1.);
    app
}

fn center(app: &App, key: Action) -> Vec2 {
    app.targets
        .iter()
        .find(|t| t.action == key)
        .unwrap_or_else(|| panic!("Missing {key:?}"))
        .bounds
        .center()
}

fn tap(app: &mut App, key: Action) {
    let p = center(app, key);
    app.pointer(1, 0, p.x, p.y, app.now + 0.04);
    app.pointer(1, 2, p.x, p.y, app.now + 0.04);
    app.frame(app.now);
}

fn type_word(app: &mut App, word: &str) {
    for c in word.chars() {
        tap(app, Action::Letter(c));
    }
}

#[test]
fn pause_and_flow_bar() {
    for (pause, delay) in [(0, 0.09), (1, 0.25)] {
        let mut app = ready();
        app.settings.pause = pause;
        app.configure();
        type_word(&mut app, "hello");
        assert_eq!(app.visible(), "Hello");
        app.frame(app.now + delay - 0.001);
        assert!(app.before.is_empty());
        app.frame(app.now + 0.002);
        assert_eq!(app.before, "Hello");
        type_word(&mut app, "world");
        app.frame(app.now + 1.);
        assert_eq!(app.before, "Hello world");
        tap(&mut app, Action::Bar(1));
        let replacement = app.alternatives[1].clone();
        tap(&mut app, Action::Pick(1));
        assert_eq!(app.before, format!("{replacement} world"));
    }
}

#[test]
fn swipe_and_cancel() {
    let mut app = ready();
    tap(&mut app, Action::Peck);
    let points: Vec<_> = "hello"
        .chars()
        .map(|c| center(&app, Action::Letter(c)))
        .collect();
    app.pointer(1, 0, points[0].x, points[0].y, app.now);
    for pair in points.windows(2) {
        for i in 1..=8 {
            let p = pair[0] + (pair[1] - pair[0]) * (i as f32 / 8.);
            app.pointer(1, 1, p.x, p.y, app.now + 0.012);
        }
    }
    app.pointer(1, 2, points[4].x, points[4].y, app.now + 0.02);
    assert!(!app.peck);
    assert!(app.current.iter().any(|s| s.eq_ignore_ascii_case("hello")));
    app.frame(app.now + 1.);
    let word = app.visible();
    app.pointer(1, 0, 100., 100., app.now);
    app.pointer(2, 0, 340., 140., app.now);
    assert_eq!(app.fingers.len(), 2);
    assert!(app.kb.composer.engine.touch(1).is_some());
    assert!(app.kb.composer.engine.touch(2).is_some());
    app.cancel();
    assert!(!app.kb.composer.engine.is_touching());
    assert_eq!(app.visible(), word);
}

#[test]
fn peck_shift_and_grapheme_delete() {
    let mut app = ready();
    tap(&mut app, Action::Peck);
    tap(&mut app, Action::Shift);
    type_word(&mut app, "sa");
    tap(&mut app, Action::Space);
    tap(&mut app, Action::Space);
    assert_eq!(app.visible(), "Sa  ");
    app.insert("👩🏽‍🚀");
    tap(&mut app, Action::Erase);
    assert_eq!(app.visible(), "Sa  ");
}

#[test]
fn privacy_preserves_text_and_isolates_learning() {
    let mut app = ready();
    app.insert("draft ");
    let saved = app.save();
    app.private();
    assert_eq!(app.before, "draft ");
    type_word(&mut app, "hello");
    app.settle();
    app.kb.composer.rate(
        "uniqueprivateword",
        noortype_engine::composer::Rating::Learn,
    );
    assert_eq!(app.save(), saved);
    app.private();
    assert_eq!(app.save(), saved);
    assert_eq!(app.before, "draft hello");
}

#[test]
fn passwords_do_not_enter_the_composer() {
    let mut app = ready();
    app.secure = true;
    app.peck = true;
    app.configure();
    app.frame(2.);
    let saved = app.save();
    let p = center(&app, Action::Letter('d'));
    app.pointer(1, 0, p.x, p.y, 2.1);
    assert!(!app.kb.composer.engine.is_touching());
    app.pointer(1, 2, p.x, p.y, 2.2);
    let f = app.frame(2.3);
    assert_eq!(f.command, "typed");
    assert!(f.before.is_empty() && app.trail.is_empty());
    assert_eq!(app.save(), saved);
}

#[test]
fn emoji_search_stays_out_of_the_field() {
    let mut app = ready();
    tap(&mut app, Action::Open(Page::Emoji));
    tap(&mut app, Action::Find);
    type_word(&mut app, "face");
    assert!(app.before.is_empty());
    tap(&mut app, Action::Enter);
    tap(&mut app, Action::Emoji(0));
    assert_eq!(app.before, "😀");
    assert_eq!(app.settings.recent, ["😀"]);
}

#[test]
fn settings_round_trip_and_keep_letters_reachable() {
    let mut app = ready();
    for opt in [3, 4, 6] {
        app.activate(Action::Option(opt));
    }
    app.activate(Action::Shade(2));
    let mut app = App::new(&app.save());
    assert!(app.settings.rainbow && app.settings.digits && app.settings.compact);
    for shape in 0..4 {
        app.settings.shape = shape;
        app.configure();
        app.frame(2.);
        for c in 'a'..='z' {
            let key = Action::Letter(c);
            let point = center(&app, key);
            assert_eq!(Dispatcher::hit(app.targets.iter(), point), Some(key));
        }
    }
}

#[test]
fn flick_digit_and_hold_accent() {
    let mut app = ready();
    app.pointer(1, 0, 27., 81., 2.);
    app.pointer(1, 1, 27., 20., 2.1);
    app.pointer(1, 2, 27., 20., 2.12);
    app.frame(2.5);
    assert_eq!(app.before, "1");
    let a = center(&app, Action::Letter('a'));
    app.pointer(1, 0, a.x, a.y, 3.);
    app.frame(3.5);
    assert!(app.choices.contains(&'ä'));
    app.pointer(1, 3, a.x, a.y, 3.6);
    assert!(app.choices.is_empty());
}

#[test]
fn one_hand_centers_still_type_the_same_word() {
    let mut app = ready();
    for shape in [2, 3] {
        app.context("", "");
        app.settings.shape = shape;
        app.configure();
        app.frame(app.now);
        type_word(&mut app, "hello");
        assert_eq!(app.visible(), "Hello");
    }
}

#[test]
fn emoji_replacement_keeps_trailing_punctuation() {
    let mut app = ready();
    app.insert("A face! ");
    app.query = "face".into();
    app.replace_emoji = true;
    app.open(Page::Emoji);
    app.frame(2.);
    tap(&mut app, Action::Emoji(0));
    assert_eq!(app.before, "A 😀! ");
}

#[test]
fn landscape_and_portrait_have_separate_layouts() {
    let mut app = ready();
    app.activate(Action::Option(6));
    app.landscape(true);
    assert_eq!(app.settings.shape(), 0);
    app.activate(Action::Option(9));
    let mut app = App::new(&app.save());
    assert_eq!(app.settings.shape(), 1);
    assert_eq!(app.height(), 1.);
    app.landscape(true);
    assert_eq!(app.settings.shape(), 0);
    assert_eq!(app.height(), SCALES[2]);
}

#[test]
fn learning_files_round_trip_and_reject_invalid_data() {
    let mut app = ready();
    app.kb
        .composer
        .rate("noortypetest", noortype_engine::composer::Rating::Learn);
    type_word(&mut app, "hello");
    app.settle();
    let words = app.export(Document::Words).unwrap();
    let mut other = ready();
    assert!(other.import(Document::Words, &words));
    assert!(other.words.iter().any(|w| w == "noortypetest"));
    let saved = other.save();
    assert!(!other.import(Document::Words, "Not a learning file"));
    assert_eq!(saved, other.save());
    other.private();
    assert!(!other.import(Document::Words, &words));
    assert!(other.export(Document::Words).is_none());
}

#[test]
fn swipe_export_requires_consent_and_a_correction() {
    let mut app = ready();
    for record in [false, true] {
        app.context("", "");
        if record {
            app.data(Data::Toggle);
            assert!(!app.settings.record);
            app.data(Data::Agree);
            app.open(Page::Letters);
            app.frame(app.now);
        }
        type_word(&mut app, "hello");
        app.settle();
        assert!(app.settings.swipes.is_empty());
        tap(&mut app, Action::Bar(0));
        tap(&mut app, Action::Pick(1));
        assert_eq!(!app.settings.swipes.is_empty(), record);
    }
    let sample = app.export(Document::Swipes).unwrap();
    assert!(sample.starts_with("keys\t540\t"));
    assert!(sample.contains("\nword\tchosen\tHello\t"));
    assert_eq!(sample.lines().nth(1).unwrap().split('\t').count(), 10);
    app.private();
    assert!(app.export(Document::Swipes).is_none());
    app.context("", "");
    type_word(&mut app, "hello");
    app.settle();
    tap(&mut app, Action::Bar(0));
    tap(&mut app, Action::Pick(1));
    app.private();
    assert_eq!(sample, app.settings.swipes);
    app.data(Data::ConfirmClear);
    assert!(app.settings.swipes.is_empty());
}

#[test]
fn android_theme_text_and_all_parts_round_trip() {
    let input = "Shared from Android\nNoorType theme\nname: Sea\nbackground: #00010203\nkey: #80efac01\ncorner: 4.5\ngap: 22\nrainbow: on\nfoo: future";
    let skin = Skin::read(input).unwrap();
    assert_eq!(skin.name, "Sea");
    assert_eq!(skin[Part::Background], 0xff010203);
    assert_eq!(skin[Part::Key], 0x80efac01);
    assert_eq!(skin[Part::Corner], 45);
    assert_eq!(skin[Part::Gap], 80);
    assert_eq!(skin[Part::Rainbow], 1);
    assert_eq!(skin.write().lines().count(), 31);
    assert_eq!(Skin::read(&skin.write()).unwrap(), skin);
    assert!(Skin::read("not a theme").is_none());
}

#[test]
fn theme_editor_preview_reset_rename_and_export() {
    use StyleAction::*;
    let mut app = ready();
    tap(&mut app, Action::Open(Page::Menu));
    tap(&mut app, Action::Open(Page::Theme));
    tap(&mut app, Action::Style(New));
    tap(&mut app, Action::Style(Edit(Part::Key)));
    let original = app.settings.skin();
    app.pointer(2, 0, 128., 65., 3.);
    app.pointer(2, 1, 510., 65., 3.1);
    app.pointer(2, 2, 510., 65., 3.2);
    assert_eq!(app.settings.skin()[Part::Key] >> 16 & 255, 255);
    assert!(
        app.frame(3.3)
            .draw
            .iter()
            .any(|d| matches!(d, Draw::Gradient(..)))
    );
    tap(&mut app, Action::Style(Reset));
    assert_eq!(app.settings.skin(), original);
    tap(&mut app, Action::Open(Page::Design));
    tap(&mut app, Action::Style(Rename));
    type_word(&mut app, "forest");
    tap(&mut app, Action::Enter);
    assert_eq!(app.settings.skin().name, "forest");
    assert!(app.before.is_empty());
    tap(&mut app, Action::Style(Night));
    app.activate(Action::Shade(0));
    assert!(app.settings.custom().is_none());
    let mut restored = App::new(&app.save());
    restored.system_dark(true);
    assert_eq!(restored.settings.skin().name, "forest");
    let data = restored.export(Document::Theme).unwrap();
    assert!(app.import(Document::Theme, &data));
    assert_eq!(app.settings.skin().name, "forest 2");
    app.style(Confirm);
    assert!(app.settings.custom().is_none());
    app.system_dark(true);
    assert_eq!(app.settings.skin().name, "forest");
}

#[test]
fn drag_handles_resize_the_keyboard_without_typing() {
    use Handle::*;
    let mut app = ready();
    app.open(Page::Resize);
    app.frame(1.);
    tap(&mut app, Action::Drag(Shape(2)));
    let mut drag = |a: Handle, dx: f32, dy: f32| {
        let p = center(&app, Action::Drag(a));
        app.pointer(2, 0, p.x, p.y, app.now + 0.1);
        app.pointer(2, 2, p.x + dx, p.y + dy, app.now + 0.1);
        app.frame(app.now);
    };
    drag(Side, -61., 0.);
    drag(Bottom, 0., -37.);
    drag(Bend, -50., 0.);
    drag(Top, 0., -21.);
    drag(Bar, 22., 0.);
    let d = app.settings.size();
    assert!(d.hand < 0.7 && d.bend < 1. && d.lift > 0.1 && d.bar > 1.);
    assert!(app.height() > 1.2);
    assert_eq!(app.visible(), "");
    tap(&mut app, Action::Open(Page::Letters));
    type_word(&mut app, "hello");
    assert_eq!(app.visible(), "Hello");
    let mut app = App::new(&app.save());
    assert_eq!(app.settings.size(), d);
    app.landscape(true);
    assert_eq!(app.settings.size(), Dimensions::default());
}

#[test]
fn preferences_reach_the_engine_and_survive_restart() {
    let mut app = ready();
    app.field_caps = false;
    app.activate(Action::Option(0));
    assert_eq!(app.shift(), Shift::None);
    app.preference(Preference::Curly);
    app.type_char('"');
    assert_eq!(app.before, "\"");
    app.tune(Slider::Pause, 160.);
    app.tune(Slider::Hold, 512.);
    app.activate(Action::Option(10));
    app.activate(Action::Option(10));
    let mut app = App::new(&app.save());
    assert_eq!(app.settings.pause_ms(), 50);
    assert_eq!(app.settings.prefs.hold, 800);
    assert!(!app.kb.composer.options.curly_quotes);
    assert!(app.settings.prefs.list);
    app.frame(1.);
    type_word(&mut app, "hello");
    tap(&mut app, Action::Slot(1));
    assert!(!app.before.is_empty());
    assert!(app.current.is_empty());
}

#[test]
fn clipboard_persists_pins_only() {
    let mut app = ready();
    app.paste("temporary");
    app.paste("pin me");
    assert!(!app.save().contains("temporary"));
    app.activate(Action::Pin(0));
    let mut restored = App::new(&app.save());
    assert!(restored.clips.is_empty());
    restored.activate(Action::Clip(0));
    assert_eq!(restored.before, "pin me");
    restored.private();
    restored.paste("private");
    assert!(restored.clips.is_empty());
    restored.activate(Action::Clip(0));
    assert_eq!(restored.before, "pin meprivate");
    restored.private();
    restored.activate(Action::Pin(0));
    assert!(!restored.save().contains("pin me"));
}

#[test]
fn recent_emoji_follows_the_held_finger_and_can_be_cancelled() {
    let mut app = ready();
    app.settings.recent.push("😀".into());
    let start = center(&app, Action::Open(Page::Symbols));
    for phase in [3, 2] {
        app.pointer(1, 0, start.x, start.y, 2.);
        app.pointer(1, 1, start.x, start.y - 50., 2.1);
        let r = app.quick.as_ref().unwrap().cells[0].1;
        app.frame(2.15);
        app.pointer(1, phase, r.center().x, r.center().y, 2.3);
        assert!(app.quick.is_none());
        if phase == 3 {
            assert!(app.visible().is_empty());
        }
    }
    assert_eq!(app.visible(), "😀");
    assert_eq!(app.page, Page::Letters);
}

#[test]
fn curved_key_edges_and_touch_animation_stay_finite() {
    let mut app = ready();
    app.activate(Action::Shade(2));
    app.settings.shape = 2;
    app.configure();
    let f = app.frame(2.);
    assert!(f.draw.iter().any(|d| matches!(d, Draw::Mesh(..))));
    type_word(&mut app, "hello");
    let f = app.frame(app.now + 0.01);
    assert!(f.draw.iter().any(|d| matches!(d, Draw::Line(..))));
    assert!(!serde_json::to_string(&f.draw).unwrap().contains("null"));
    assert_eq!(app.visible(), "Hello");
}

#[test]
fn hold_period_offers_punctuation() {
    let mut app = ready();
    let p = center(&app, Action::Type('.'));
    app.pointer(2, 0, p.x, p.y, 2.);
    app.frame(2.5);
    assert!(app.choices.contains(&'?'));
    app.pointer(2, 3, p.x, p.y, 2.6);
    assert!(app.choices.is_empty() && app.visible().is_empty());
}

#[test]
fn selections_replace_unicode_and_support_undo() {
    let mut app = ready();
    app.select("a", "👩🏽‍🚀b", 1 + "👩🏽‍🚀".encode_utf16().count());
    assert_eq!(app.copy_text(), "👩🏽‍🚀");
    app.paste("new");
    assert_eq!(app.visible() + &app.after, "anewb");
    app.edit(8);
    assert_eq!(app.copy_text(), "👩🏽‍🚀");
    app.edit(9);
    assert_eq!(app.visible() + &app.after, "anewb");
    app.edit(10);
    app.edit(12);
    assert_eq!(app.frame(2.).copy.as_deref(), Some("anewb"));
    assert_eq!(app.before, "");
    app.insert("one two");
    app.navigate(13, true);
    assert_eq!(app.copy_text(), "two");
    app.back();
    assert_eq!(app.before, "one ");
}

#[test]
fn replacing_selected_text_with_a_swipe_keeps_the_suffix() {
    let mut app = ready();
    app.select("before old", " after", 7);
    type_word(&mut app, "hello");
    app.settle();
    assert_eq!(app.before, "before hello");
    assert_eq!(app.after, " after");
}

#[test]
fn permanent_case_and_compact_search() {
    let mut app = ready();
    type_word(&mut app, "hello");
    app.word_menu(0, true);
    app.activate(Action::Rate(10));
    assert_eq!(app.before, "HELLO");
    let mut restored = App::new(&app.save());
    assert_eq!(restored.kb.composer.written_as("hello", "say "), "HELLO");

    restored.settings.compact = true;
    restored.configure();
    restored.activate(Action::Find);
    restored.frame(2.);
    assert!(center(&restored, Action::Letter('q')).y > restored.settings.bar_height());
    restored.open(Page::Emoji);
    restored.open(Page::Letters);
    restored.frame(3.);
    assert!(center(&restored, Action::Letter('q')).y < restored.settings.bar_height());
}

#[test]
fn private_field_cannot_reenable_personalization() {
    let mut app = ready();
    app.settings.compact = true;
    app.settings.record = true;
    app.configure();
    app.require_private_field();
    app.frame(2.);
    assert!(center(&app, Action::Letter('q')).y > app.settings.bar_height());
    tap(&mut app, Action::Open(Page::Menu));
    assert!(
        !app.targets
            .iter()
            .any(|t| matches!(t.action, Action::Private | Action::Open(Page::Words)))
    );
    app.activate(Action::Private);
    app.paste("temporary");
    assert!(app.normal.is_some());
    assert!(app.clips.is_empty());
    assert!(!app.recording());
    assert!(app.export(Document::Words).is_none());
}

#[test]
fn toolbar_icons_yield_to_word_alternatives() {
    let mut app = ready();
    let frame = app.frame(1.1);
    assert!(
        frame
            .draw
            .iter()
            .filter(|d| matches!(d, Draw::Icon(..)))
            .count()
            >= 10
    );
    assert!(
        app.targets
            .iter()
            .any(|t| t.action == Action::Open(Page::Clips))
    );
    type_word(&mut app, "hello");
    assert!(app.targets.iter().any(|t| t.action == Action::Bar(0)));
    assert!(
        !app.targets
            .iter()
            .any(|t| t.action == Action::Open(Page::Clips))
    );
}
