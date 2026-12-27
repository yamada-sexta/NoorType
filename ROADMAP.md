# Roadmap

The goal: somebody who loved Nintype can switch without missing it. In order of what is planned; the owner's feedback goes first.

## Nori port

- [x] Shared Nori controls, touch handling, swipe engine and word alternatives on native desktop, web and Android
- [x] Linux IBus panel and Android Nori input service plus an in-app preview
- [x] Peck and slide, shift and lock, accents and digits, punctuation, symbols, cursor drag and backspace
- [x] Emoji search, recent emoji, word replacement, word menu, learning, private mode and local preferences
- [x] Compact bar, split and one-handed layouts with separate portrait and landscape presets, light, dark and rainbow themes, basic motion, speed and optional haptics on Android and supported browsers
- [x] Bend key edges with the arc, deform them under fingers and draw shimmer, word curves, discs, trails, rings and sliding emoji panels
- [x] Edit and share named themes using all Android theme properties and the original file format
- [x] Drag handles for height, lift, bar size, one-handed width and bend, and the split gap
- [x] Import and export learning files and optionally save, clear and export corrected swipes for replay
- [x] Timing, capitalization, phrases, bar modes, punctuation, key faces, hints, font, feedback and clipboard pins
- [x] Hold and slide over recent emoji, cancel by dragging away, and hold period for punctuation
- [x] Select, cut, copy, paste, move by word, undo and redo. Teach capitalization from the word menu
- [x] Lock private mode for fields requesting no personalization and follow preview cursor changes
- [x] Test selection and field changes in an external Android editor, IBus commits under X11 and panel rendering under Mutter Wayland
- [x] Add a native packaging script for Linux, macOS and Windows and test the extracted Linux archive
- [x] Use the same Material Symbols for keyboard controls on every host, with shortcuts when the word bar is empty
- [x] Add browser and IBus tests for swipe input, Unicode edits, theme files, rendering and cursor moves
- [x] Build the native Windows and macOS packages on the fork, run the shared tests and inspect both archives

### Verification

[Desktop build for b7c7193](https://github.com/yamada-sexta/NoorType/actions/runs/52157316492) passed 26 shared tests on Linux x86-64, Windows x86-64 and macOS arm64. The downloaded Linux archive also ran under X11 with a separate IBus client. Windows and macOS were tested by the native build jobs. Their graphical interfaces have not been tested interactively. The macOS app is ad hoc signed.

Chromium and Firefox passed the browser tests. WebKitGTK loaded the app and ran a WebAssembly typing check. On Android the debug build ran in the preview on a Xiaomi and as an input method in a separate test editor on the emulator, including light and dark landscape layouts. The phone's selected input method was left alone.

Android and Linux IBus can type into other apps. The other desktop hosts use a standalone editor. The browser version is page-local, including on iOS. The following sections track the original keyboard and future feature ideas separately from the Nori port.

## Custom owner-injected tasks that I believe are more important first

- [x] When in peck mode, all keys should get a border around them. NinType allowed customization of this by having different colored border
      outlines for the keys when in peck or swipe mode, we will leave customization for later and simply draw a white rounded border around
      all the keys. Feel free to test in emulator to see how it looked originally
- [x] On the topic of peck mode: swiping in peck mode should automatically disable peck mode and return to slide mode. It seems nintype calls
      the regular mode "slide mode", we should copy the same name to avoid confusion
- [x] Sentences and paragraphs should start capitalized by default. Keyboard right now starts all lowercased. This should be a setting
- [x] Space bar swiping up/down looks like it's acting as a word chooser. This is not a Nintype feature? Remove this unless there seems
      to be a clear reason why it was added
- [x] Woops, I forgot this one: combining the spacebar and topbar. Topbar word suggestions appear on the spacebar instead, and you can flick
      up/down on the words, or single-tap on the space to just space. Or do nothing for autospace if enabled! This is a NinType 2 feature

- [x] Dictionary and capitals from the top bar: holding a word, pecked or swiped, opens a menu to add it, never see it again, or set its
      capitals, just once or from now on. In compact mode as well, where the space bar only opens its own menu if no word is under the
      finger. Tapping a word lists all others. Known words get their capitals even if they are tapped in slide mode (london, London)

- [x] Emoji as in Nintype 2: swiping down from 123 opens them, and they slide down over the keys. Swiping up shows the recent ones as in
      Nintype 1, only while the finger is down. In compact mode, the peck key is left of the space bar

- [x] Search in the emoji menu, and emojify: a flick down from X shows emoji for the last word, and the one that is chosen takes its place

- [x] Shift goes between on and off, and two quick taps always are caps lock, until the next tap. Also inside a pecked word (iOS)
- [x] Shift that was tapped stays as it is when peck mode is entered or left. Auto capitalization can be found under that name in the settings
- [x] Flicking up from the top row opens the menu of a long press, with the finger on the digit. Flicks down for punctuation have the same
      menu, and long rows of accents (A, O) stay on the screen
- [ ] More symbols next to the ones that are flicked down, such as / : ; as Nintype 2 has them. The owner will look up the layout; do not guess
- [x] What is pecked stays as it is, as in Nintype 1: no spaces, curly quotes or periods that were not typed (S&T)

NinType 2 features would be interesting if I could get my hands on the project. It's free now!

The rest of this are AI-generated

## Daily use

- [ ] Fix what the owner notices while using it every day
- [x] Words ending in ll with one finger (all, tell, hell): 96 % instead of 77 % in simulation
- [x] A busy phone no longer looks like a resting finger ("hello" became "Beryl", "and" became "ABCs")
- [x] Big words with two thumbs: one may wait on its key, or be there early, while the other goes on. Lost long words: 1 % instead of 5 %
      in simulation, 5 % instead of 22 % with early thumbs
- [x] Swipes that were corrected can be saved and exported, to be replayed here (`cargo run --release --example replay`)
- [x] Flicks for punctuation as in Nintype 2 (off by default), as somebody with an iPhone reported them: B, N, M down for a period, C, V down for
      a comma, backspace and enter up for ?, backspace down for !, enter down for the menu. Ours as well: shift down for !
- [x] Swiping right from 123 opens the emoji
- [x] Address bars show that they are in peck mode, and it can be switched off there
- [ ] Go through the owner's misread swipes. Letters that were left out are the weakest point in simulation
- [ ] Other languages: Android has word lists in the same format for about 25, Spanish first. Needs a list per language, a way to switch, and
      layouts with other letters (ñ)
- [ ] The space bar's flash that shows when a pause ends the word: could follow the typing rhythm. Ask the owner what he meant by "averaged out"
- [ ] A current Gradle plugin (8.5.1 or later aligns libraries for 16 KB pages by itself), target the current Android

## The look and feel of Nintype

Everything can be switched off, and its strength set, as in Nintype. Two eased fingers drive most of it: position, direction and
how much each is active.

- [x] Rings where a finger lets go, and a cursor that shrinks away
- [x] Jiggle: keys near a finger lean toward or away from it and follow its movement
- [x] Keys that sink under the finger; ticks while sliding
- [x] The word as a curve through its keys, drawn from start to end under the letters
- [x] Edges that light up around the finger
- [x] A theme like Nintype's first one, light and dark, with thin round letters
- [x] The owner's theme: black, with rainbow LCD (light on the edges), trail, disc and rings
- [x] Canvas keeps up with 120 Hz on a Pixel 9a: fewer than 1 % late frames, so no OpenGL ES
- [x] The top bar like Nintype's: the text flows by, other words above and below each, choose by sliding
- [ ] Merge two words, or split one, in the bar
- [ ] Rainbow, shine, wind behind the curve when typing fast; sounds that follow the finger
- [ ] Jiggle for the curve and the rings as well

## Customization

- [x] Theme editor: every color, row stripes, gradients, corners, gaps, bevel, outlines for slide and peck mode, separate for light and dark
- [x] Share themes as files or text
- [ ] Fonts, also from a file
- [ ] From Nintype's theme menu: patterns on the keys, colors that follow each row or letter, shadows at the sides
- [x] Resize and move by dragging, split and one-handed layouts, upright and in landscape. For one hand, the rows are an arc like that of
      Nintype 1; a split keyboard has a B for each thumb
- [ ] From Nintype: halves of different sizes (30/70), a split space bar, layouts that change by themselves for some apps
- [ ] Own keys and shortcuts, flicks for symbols, text shortcuts
- [ ] Sound sets

## Later

- [ ] Selecting text by dragging from backspace
- [ ] Corrections for pecked words
- [x] Typing speed in the space bar
- [ ] Results of calculations in the bar, in place of the words around
- [ ] Statistics, on the phone only
- [ ] F-Droid/Obtanium/Accrescent/some distribution channel

## Done

- [x] 0.0.7: emoji that slide in, search, emoji for the last word, the menu of held words, unit tests of the app
- [x] 0.0.6: another package, com.nqind.noortype, so a new app for Android; no icon of its own for now
- [x] 0.0.5: NoorType™. Slide and peck mode, the rainbow theme, big words with two thumbs, symbols and flicks like Nintype, compact mode
- [x] 0.0.4: the flowing top bar, other words above and below every word, typing speed
- [x] 0.0.3: jiggle, light, rings, trail and word curve; a classic theme; shift is about the next word
- [x] 0.0.2: the engine in Rust
- [x] 0.0.1: engine, autospace, learning, top bar, menu, settings, emoji, clipboard, text editing, private mode, apostrophe key, open word list
