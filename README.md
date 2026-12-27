# NoorType™

A free and open source swipe keyboard for Android, desktop and the web, for everyone who misses Nintype: swipe with two thumbs at once, tap in between, and
let short pauses put the spaces.

Early days: it is good enough for daily typing in English, has the first of the effects that made Nintype pretty, and lacks some of
its adjustments. [ROADMAP.md](ROADMAP.md) says what is next.

<img src="docs/nori-keyboard.png" alt="Nori keyboard with Material Symbols and the empty suggestion bar shortcuts" width="360">
<img src="docs/nori-menu.png" alt="Nori keyboard menu with typing, editing and theme controls" width="360">

## Run the Nori keyboard

This fork shares one Rust keyboard between the native desktop app, the browser and Android. The desktop app and web page open with a text field. On Linux there is also an experimental IBus panel for typing in other apps.

Cargo fetches [Nori from Shrimply](https://github.com/soirihiroka/shrimply/tree/da743556645c1cd0cb1b8f038e91ec12947551b7/editor/crates/nori) by Git revision. You do not need a sibling checkout. The first build downloads Shrimply's submodules and shader tools, which can take several minutes. Run Cargo inside `ui/` so rustup selects the pinned toolchain.

### Desktop

    cd ui
    cargo run --locked

Swipe with the mouse or a touchscreen, or use the physical keyboard. Use Ctrl (Command on Mac) with A, C, X, V, Z and Shift+Z to select all, copy, cut, paste, undo and redo. Copy without a selection copies the draft. **Edit text** also offers selection, arrow keys and word jumps. In an input method, the receiving app handles those commands and may support only some of them. The app stores keyboard preferences and learning data in its local data directory. It does not save the draft.

Build a native archive with `python3 package-desktop.py` inside `ui/`. The output in `ui/build/` contains a Linux executable and IBus launcher, a Windows executable or an ad hoc signed macOS app, depending on the build machine. The **Desktop packages** workflow runs the tests and builds all three archives on demand. These are standalone apps. Only Android and Linux have system input methods in this fork. On other devices, including iOS, use the browser version.

### Linux input method

With IBus running, install the system Python bindings for GObject, GTK 3, IBus and Cairo. Build the desktop app first. In one terminal run the panel and in another select it.

    cd ui
    cargo build --locked
    ./ibus.py

    ibus engine noortype

For the Linux archive, extract the entire folder and run `./ibus.py` next to the executable. The component lasts for this session. Switch to your previous input method before stopping the panel. Word correction applies to the text entered through the panel since focus changed. For reliable replacement use a client that supports IBus surrounding text. It hides in fields marked private or hidden. Window placement depends on the compositor.

### Browser

    cd ui
    cargo install wasm-bindgen-cli --version 0.2.130 --locked --root build/tools
    ./build-web.sh
    python3 -m http.server 8000 --bind 127.0.0.1 --directory build/web

Open [localhost:8000](http://localhost:8000). Serve the contents of `ui/build/web/` together, including the Wasm file and font. All recognition runs in the page. Preferences and learned words are in browser local storage for the origin. The page cannot register a system keyboard.

### Android

Build the fork as described below. Select **Try the Nori keyboard** in NoorType™ to test it without changing your Android keyboard. To use it in other apps, enable and choose **NoorType™ Nori** in the Android input method settings. The original **NoorType™** input method is still available. The two keyboards keep separate settings and learning files. Nori locks private mode in fields that request no personalized learning. Passwords bypass prediction and context reads. Open Nori's menu to change its settings. The desktop app, Android and web remember the shape and height separately for portrait and landscape.

### Gestures

When the suggestion bar is empty, use its shortcuts for themes, clipboard, text editing and settings. The nine dots open the main menu. Use the keyboard icon to return from a panel.

Swipe up from **123** and lift over a recent emoji to insert it. Drag away to cancel. Swipe down from **123** for the full picker, or down from **X** to replace the preceding word with a matching emoji. Hold the period key for punctuation. Hold a word in the bar to change its spelling or rating. Choose an **Always** spelling to teach the keyboard how to capitalize it.

### Typing and preferences

**Settings** includes Flow, Slots and List suggestion bars, auto capitalization for all text or only fields that request it, curly quotes and phrase suggestions. Use **Timing & motion** for pause and hold delays, jiggle, light and sink. Android and supported browsers can play key sounds and give tactile feedback.

Under **Edit text → Clipboard**, pin an item to save it on the device. Recent unpinned clips stay in memory during the session. The panel remembers explicit copy and paste operations. It ignores clips marked sensitive by Android and skips private sessions.

### Resize the keyboard

In **Menu → Settings**, use the next-page arrow and choose **Resize**. Pick Full, Split, Left or Right. Drag Height and Lift vertically and the other handles horizontally. **Reset** restores the current orientation. **Done** returns to typing.

### Edit and share themes

Open **Menu → Themes** to pick a preset, follow the system appearance or create a named copy. Tap a saved theme to edit it. The arrow in the header pages through the 29 properties. Drag a channel to change a color, opacity or size. **Reset** undoes the current adjustment. **All colors** changes hue, saturation and brightness together. The keyboard icon returns to typing.

**Use at night** assigns the active custom theme to dark mode. Choose a different daytime theme while in light mode. **Import** and **Export** use the original Android `NoorType theme` text format. Import keeps both copies if the name is already taken.

### Move your words and review corrections

Choose **Menu → My words → My data**. **Export words** writes the original Android learning format. Import adds saved words and replaces correction and phrase history, so export a backup first. Files can contain personal text. Keep them somewhere private.

**Save misreads** is off by default. Enabling it saves corrected words, suggestions, the layout and finger paths locally, up to 2 MB. **Stop recording** leaves earlier examples intact. Use **Clear swipes** to erase them or **Export swipes** to read them with the engine's replay example. Private and password fields skip recording and file access.

### Platform differences

The same Nori layout, controls, dictionary and gesture recognizer run in all four hosts. Android handles secure fields, editor actions and system document pickers. Linux IBus forwards editing commands to the focused app and can only correct the text entered through its own panel. Windows and macOS run a standalone editor. The web page works inside the browser, with clipboard access and feedback subject to browser support. Custom themes and learning can move between installations by file. There is no automatic sync.

### Test the hosts

Run these commands in `ui/` after building the web page. Playwright uses a local server and fresh profiles for the tests. The browser tools stay in the ignored build directory.

    npm install --prefix build/browser playwright@1.64.0
    node build/browser/node_modules/playwright/cli.js install chromium firefox
    node test-web.cjs chromium firefox

On Linux, install Xvfb, xauth, D-Bus, libXtst and the IBus dependencies above. Run `cargo build --locked` and `./test-ibus.sh`. The test starts an isolated display and IBus session. It checks the rendered panel, insertion, deletion and the behavior after an external cursor move.

## What the original Android keyboard does

<img src="docs/keyboard.png" alt="The word hello, swiped, as a curve through its letters" width="360">
<img src="docs/rainbow.png" alt="The black theme with rainbow colors around the finger" width="360">

- **Swiping with any number of fingers.** A word can be one swipe, or several, or taps and swipes mixed, from both hands.
- **Autospace.** Lifting the fingers for a moment ends the word. How long is up to you.
- **An apostrophe right of the L**, to swipe or tap through: it's, don't, we'll.
- **Learning.** New words after some use, what you usually correct, and which words follow each other. Hold a word in the bar to add it to the
  dictionary, to never see it again, or to say how its capitals are, once or from now on. *My words* lists everything, rates words and saves it all to a file.
- **A top bar where the text flows by**, each word with what else it could have been above and below. Swipe a word up or
  down to trade places with one of them, also further back, or tap it for all of them. Or have three slots, or a list. And a menu: emoji, clipboard, text editing, private mode. Swiping
  down from 123 opens the emoji, which slide over the keys. Swiping up shows the ones you used last while the finger stays down: lift it from one to type it.
- **Words to emoji.** Flick down from X and choose an emoji for the last word. All emoji can be searched, too, from their menu.
- **Digits by flicking.** Up from a letter of the top row is its digit. Keep the finger down and slide on for the symbols next to it.
- **Compact, if you want:** no top bar, the words flow through the space bar, as in Nintype 2. Flick or hold them there. Enter, or the space bar next to them, is held for the menu.
- **Punctuation without looking for it.** Two quick taps on space are a period. And, if you want, flicks as in Nintype 2: down from
  B, N or M for a period, from C or V for a comma, up from backspace for a question mark, down for an exclamation mark.
- **It moves.** Keys lean toward the finger, their edges light up, fingers leave a trail and rings, and the word is drawn as a curve through
  its letters. Each of these has its strength, or can be off.
- **As large as you like, and where your thumbs are.** Drag the keyboard to size, move it to one side for one hand, where the rows go around your thumb in an arc as in Nintype, or split it for two thumbs.
  Upright and landscape each have their own layout.
- **Themes of your own.** Take one of the ready-made ones and change its colors, corners, gaps, edges and stripes, with the keyboard right
  above it to try. One for light and one for dark mode, if you want, and they can be shared as text.
- **Settings that show at once** on the keyboard: height, number row, vibration and more.
- **Your typing speed** in the space bar, if you want.
- **Private.** The app has no internet permission. Passwords never reach the engine, and private mode learns nothing. Who wants to
  help can let it save the swipes it misread, for a file to export.

## Install

For the original Android keyboard, get the APK from [Releases](https://github.com/Noorquacker/NoorType/releases), open NoorType™, and follow the two steps at the top. Android 7 or later.

If you came from Nintype, look at *Words in the top bar* and *Motion* in the settings.

## Build

You need the Android SDK, JDK 17, the NDK (r27) and Rust from [rustup](https://rustup.rs), which gets the right version by itself.

    rustup target add --toolchain nightly-2026-11-26 aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
    ./gradlew :app:assembleDebug

For a single device, append `-Pabi=arm64-v8a`, `-Pabi=armeabi-v7a` or `-Pabi=x86_64`. The debug APK is in `app/build/outputs/apk/debug/`.

`local.properties` takes `sdk.dir`, and if needed `noortype.ndkPath`.

The engine is written in Rust and also runs on a desktop:

    cd engine
    cargo test
    cargo run --release --example swipe -- hello keyboard

## Where things are

- `engine/`: turns touches into words. [CLAUDE.md](CLAUDE.md) has a map of it.
- `ui/` contains the Nori keyboard, desktop app, Linux IBus host and browser build.
- `app/` contains the original Android keyboard, the Nori input service and preview, and shared assets.
- `tools/`: scripts that make the word list and the emoji list.

## Relation to Nintype

NoorType™, known as EightType until 0.0.4, is an independent project and not connected to Nintype or its author. To feel the same, its engine was written anew after taking Nintype's
Android version apart: it works in the same way, and the numbers that weigh its scores (`engine/src/tuning.rs`) are the same. This
repository contains none of its code, word lists, graphics or sounds. Nintype and its successor
are sold for iOS: if you have an iPhone, get those.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). The data comes from others, see [THIRD_PARTY.md](THIRD_PARTY.md).
