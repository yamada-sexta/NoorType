# NoorType™, for agents

A FOSS swipe keyboard for Android, desktop and the web. Read this, then `ROADMAP.md` for what is next. Keep both true: update them in the commit that changes
what they say.

People see the name with the ™. Up to 0.0.4 it was EightType, and up to 0.0.5 the app's id was `com.nqind.eighttype`. Now it is
`com.nqind.noortype`, for Android another app. The id has to stay from here on, or nobody can update.

## Never

- **Never commit anything of `decomp/`**, or copy from it into tracked files: no decompiled code, word lists, graphics, sounds, shaders. It is
  gitignored, exists only on the owner's machine, and is there to look up how Nintype behaves. Behavior and numbers may be reimplemented, in
  code of our own.
- Never commit `keystore.properties` or a keystore. Losing the release key (`~/.android/eighttype-release.jks`) means that nobody can update.
- Never add the internet permission, or log what is typed.
- Never raise the version or make a GitHub release without asking the owner first. Commit and push without asking, whenever something is done and
  tested.
- If the owner's phone is connected, install the signed release build there when a change is done and tested. Nothing else on it without asking: no
  typing, no settings, no other apps. Always name the device: `adb -s ...`.
- The bar shows what each word could be instead at practically all times while typing. Nothing else may take that place without asking.

## Nori port

The fork keeps the original Android input method and adds a second one. The shared keyboard is in `ui/`. Use the pinned Git dependencies from Shrimply in `ui/Cargo.toml`. Run Cargo inside `ui/` to use Shrimply’s nightly. Keep the default JNI feature for the original app. The Nori hosts use the engine without JNI and Android has its own UI binding.

- `ui/src/lib.rs`, `edit.rs`, `editor.rs`, `input.rs` hold state, text editing and touch handling.
- `ui/src/preferences.rs` has additional typing, appearance and motion options and their sliders. Keep unpinned clipboard entries in memory only.
- `ui/src/motion.rs` paints deformed key surfaces, word curves and touch effects. `quick.rs` tracks the held finger over recent emoji.
- `ui/src/resize.rs` and `view_resize.rs` edit height, lift, bar size, gap and one-hand geometry independently per orientation.
- `ui/src/theme.rs` and `view_theme.rs` implement themes. Match Android ARGB colors and sizes in tenths. Keep editor controls readable even if the custom keys are transparent.
- `ui/src/files.rs` shares the original learning format and replay format. Recording requires explicit consent and is disabled in private fields. Android document operations go through `NoriFiles.java`.
- `ui/src/view_icons.rs` selects Material Symbols. Regenerate the subset and code points with `python3 tools/make_icons.py /path/to/shrimply` using fontTools and the revision in Cargo.toml. Keep the license next to the font.
- `ui/src/view.rs` and `arc.rs` lay out and paint keys, words and panels using Nori. Each platform draws the same commands.
- `ui/src/desktop/`, `ui/ibus.py`, `ui/src/web.rs`, `ui/web/` and `ui/src/android.rs` are hosts.
- `app/.../NoriService.java`, `NoriActivity.java` and `NoriView.java` connect to Android. Password input must skip context reads and prediction. Keep private mode locked for fields requesting no personalization. Never store private learning.

## Map

| Path | What |
|---|---|
| `engine/src/engine.rs` | `Engine`: touches in, scored words out. Start reading here |
| `engine/src/composer.rs` | `Composer`: the engine and all that learns |
| `engine/src/keyboard.rs` | `Keyboard`: both, with positions in pixels, and the keys that are dragged. What the app uses |
| `engine/src/sampler.rs`, `timeline.rs` | From touches to the points of a stroke, and from strokes to what the search goes through |
| `engine/src/search.rs` | The beam search through the dictionary. The heart, and the slowest part |
| `engine/src/keys.rs` | `Layout`: from keys on the screen to the units of the engine (a row is 54 high) |
| `engine/src/spacing.rs` | Spaces around words, punctuation, endings such as 's |
| `engine/src/tuning.rs` | Curves that the scores depend on |
| `engine/src/jni.rs`, `engine/android/` | The native methods, and `SwipeKeyboard.java`, the only class the app needs to know |
| `app/.../KeyboardService.java` | The input method: what is typed, the bar, panels, modes |
| `app/.../KeyboardView.java` | Keys: layout, touches, the frames, and in which order things are drawn |
| `app/.../TopBar.java`, `FlowBar.java` | The bar: the flowing text of Nintype (`FlowBar`), or slots, or a list. In compact mode the former is in the space bar, and `KeyboardView` gets its touches |
| `app/.../WordPanel.java` | The menu of a held word: capitals, dictionary. `KeyboardService.openWord()` says what its buttons do |
| `app/.../EmojiPanel.java`, `QuickEmoji.java`, `Blind.java` | All emoji; the recent ones while a finger is held; how the former slide over the keys |
| `app/.../EmojiSearch.java`, `EmojiWords.java` | The search field above the keyboard and what it finds; which emoji fit a word |
| `app/.../Characters.java` | What is one character and what is one word in the text: emoji of several parts, for the bar and backspace |
| `app/.../Strokes.java`, `Misreadings.java` | Touches of the word being typed; those of words that were corrected, in a file if the user wants |
| `app/.../Theme.java`, `Themes.java`, `Colors.java` | A theme as data and as text; the ready-made ones and those of the user; what is drawn with, after the settings had their say |
| `app/.../ThemesActivity.java`, `ThemeActivity.java`, `ThemePreview.java`, `ColorPicker.java` | Choosing and changing themes, with the real `KeyboardView` as the picture |
| `app/.../Shape.java`, `Resizer.java` | Size and layout: full, one hand, split, for upright and wide screens; the handles to drag it. `KeyboardService.applyShape()` |
| `app/.../Arc.java` | The bent rows for one hand. See below |
| `app/.../ShiftTaps.java` | What taps on shift do |
| `app/.../Rainbow.java`, `Shimmer.java` | Moving colors of the rainbow theme; its curve, that glows and bursts into streaks |
| `app/.../Speed.java` | Words per minute for the space bar |
| `app/.../KeyPainter.java`, `KeyMesh.java`, `Pulls.java` | Keys as pictures that bend: `Pulls` says how far each point moves, the mesh does it |
| `app/.../FingerPainter.java`, `WordCurve.java`, `Fabric.java` | Trail, disc and rings; the word as a curve; the background |
| `app/.../Settings.java`, `res/xml/settings.xml` | A setting is a line in each, and a string |
| `tools/` | `make_words.py`, `make_emoji.py`: where the assets come from |

## Check

    (cd ui && python3 package-desktop.py)    # native desktop archive
    (cd ui && cargo fmt --check && cargo clippy --locked --all-targets && cargo test --locked && ./build-web.sh)
    (cd ui && node test-web.cjs chromium firefox)    # setup in README
    (cd ui && cargo build --locked && ./test-ibus.sh)  # isolated Linux session
    cd engine && cargo fmt --check && cargo clippy --all-targets && cargo test
    cd engine && cargo run --release --example swipe -- --random 2000
    cd engine && cargo run --release --example replay -- misread-swipes.txt    # exported by the app
    ./gradlew :app:testDebugUnitTest
    ./gradlew :app:assembleDebug

The swipe example tells how many simulated swipes come out right, and how long a search takes.

The debug build is a separate app (`com.nqind.noortype.debug`), so it can live next to the release.

- Changes of scores, the layout or the word list: measure before and after on many words, one and two fingers, common words, contractions, and
  words ending in l. One good example proves nothing.
- Anything visible: look at it in an emulator, in both themes and in landscape.
- `adb shell input swipe` waits for the app, so on a busy machine fake swipes have holes and pauses of random length. A wrong word there is
  only a bug if the recorded touches give it again on a desktop.

## Good to know

- **The pause decides a lot.** Default 250 ms; the owner uses 90. Test with both. With 250, taps 180 ms apart are one word.
- Flicks and long presses share one menu (`accents.rs`). What a flick from a letter offers is a text, the default first:
  `KeyboardService.flickOf()`. Only the top row has flicks up, because from the others that is a swipe ("lo").
- With an `Arc`, everything goes on with straight rows: the pictures of the keys, `KeyBox.bounds`, the engine. `KeyMesh` bends what is drawn, and
  `KeyboardView` straightens touches before anyone else gets them. Simulated swipes come out as well as without it (one finger 89.3 % and
  89.6 %, two 91.8 % both). The bend is that of Nintype 1, measured on its screen (`ArcTest`): keys stay upright, lower rows are only a bit shorter,
  and the third next to the thumb hardly changes, as the thumb moves sideways too. Stronger was tried: "way too strong". Keys with a `KeyBox.place` are not bent. What is drawn at a finger or a key is on the screen: `KeyBox.x`, `y`.
- On a split keyboard the engine gets to know where the keys really are. Hiding the gap from it was tried: words that one finger swipes across
  it then come out right less often (73 % instead of 88 % with a gap of three keys). `--example swipe -- --random 2000 216` simulates a gap of four keys.
- In peck mode, nothing is changed or added to what is typed: no spaces, no curly quotes, no period for two spaces. The owner wants that from Nintype 1.
- Caps lock lasts until shift is tapped or the field changes. The engine forgets it with `setTextBefore()`, so call `tellBefore()` instead.
- A theme of the user is a setting named `theme/` and its name, with the text as the value. A new part of a theme is a line in `Theme.Part`,
  one in `Colors`, and a string; old texts get its usual value. When the drawing changes, compare pictures of the ready-made themes.
- The emulator with `-gpu swiftshader_indirect` crashes when the color picker opens. With `-gpu host` it does not.
- `onUpdateSelection` comes late, and for fields in the same process at once, even before `commitText` returns.
- Passwords are typed letter by letter and never reach the engine. Fields for addresses begin in peck mode, but browsers also search there, so
  swiping works; no capitals or spaces by themselves, and what is pecked there is not learned. Private mode has an engine of its own; close it only after
  `super.onDestroy()`, which still calls `onFinishInputView()`.
- Drawing is plain Canvas. Lengths of effects are in units of 1/540 of the width, as in Nintype (`KeyPainter.unit`). Bending needs Android 10
  (`Canvas.drawVertices`); before that, keys stay still. Frames only come while a word is open or something moves.
- While emoji are searched, `getCurrentInputConnection()` is the search field, so everything types there. To reach the app, end the search
  first. Nothing is learned from it.
- Before anything is done with a word of the bar, the open one is finished (`KeyboardService.settle()`), because that moves the others.
- How a word is written is in its flags; a new one gets them from its first use, without the capital that starts a sentence. In slide mode
  a tapped word is written as the dictionary has it, with what was tapped right after it in the suggestions; in peck mode it stays as it is.
- `&` in the dictionary stands for everything that is not a letter, such as apostrophes.
- The order of the float operations in the engine is on purpose: its scores were the same as Nintype's, bit for bit. `sort.rs` is there for the
  same reason. If you rearrange something for beauty, compare the scores on many words.
- `unsafe` is forbidden in the engine, except for the one line that Java needs to find the library. Java holds a number for each keyboard, not a
  pointer, and a panic becomes an exception.
- Tests that feed nonsense to the engine can fill the memory of the whole machine if they find a bug (it happened). Run new ones with a limit:
  `systemd-run --user --scope -p MemoryMax=3G -p MemorySwapMax=0 cargo test`.
- Native libraries are compressed in the APK because this version of the Gradle plugin does not align them for pages of 16 KB.
- Up to 0.0.1 the engine was C++. On the owner's machine, `decomp/compare/` runs that one and the one in Rust side by side on random typing (`run.sh`),
  and `decomp/oracle/` compared the C++ one with the original, without differences. Deliberate changes since: endings after apostrophes (`Composer`).
- Opening the settings stores every default. If one changes, what is stored has to be changed once as well, or only new users get it. Test
  updates with the last released APK whose settings were opened.

## Style

Small files, plain Java and Rust. Keep dependencies for the Nori hosts in `ui/`. The standalone engine and original Android app only need the `jni` crate and JUnit for tests. What needs no Android is in classes of its own and has
tests in `app/src/test/`. Comments say why, in simple words. Commit subjects are short and plain, details as a list.
Better many small commits than one large one, each about one thing and building by itself, so that the history can be followed. What the owner
cares about most is the number of the release.
No emojis in docs. Settings and strings in plain English.

## Release

Only after the owner said yes.

1. Raise `versionCode` and `versionName` in `app/build.gradle`.
2. `./gradlew :app:assembleRelease`, and try that APK in an emulator, not only the debug one.
3. Check that `git ls-files` has nothing of `decomp/`.
4. Commit, tag `v1.2.3`, push both, `gh release create` with the APK as `NoorType-1.2.3.apk` and notes for users.
