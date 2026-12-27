# Data and code from others

- `app/src/main/assets/words.tsv` is made from the English (US) word list of the
  [Android Open Source Project](https://android.googlesource.com/platform/packages/inputmethods/LatinIME/+/refs/heads/main/dictionaries/),
  Copyright (c) The Android Open Source Project, under the [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0). Changed by
  `tools/make_words.py`: other scores, some words left out, and those of `tools/extra_words.txt` added.
- `app/src/main/assets/emoji.tsv` and `emoji_words.tsv` are made from Unicode's [emoji-test.txt](https://unicode.org/Public/emoji/latest/emoji-test.txt), the
  latter also from the English annotations of [CLDR](https://github.com/unicode-org/cldr) 48, © Unicode, Inc., under the
  [Unicode License](https://www.unicode.org/license.txt).
- The symbols in `app/src/main/res/drawable/` are partly Google's [Material Icons](https://github.com/google/material-design-icons), under the Apache License 2.0.
- `app/src/main/assets/font/quicksand.ttf` is [Quicksand](https://github.com/andrew-paglinawan/QuicksandFamily), Copyright 2011 The Quicksand Project
  Authors, under the SIL Open Font License 1.1, which is next to it.
- The engine is linked with the Rust standard library and the crates [jni](https://github.com/jni-rs/jni-rs), jni-sys, cesu8, cfg-if, combine, bytes, log, memchr
  and thiserror, all under the MIT license, most of them also under the Apache License 2.0. `cargo tree` in `engine/` lists them.
- `app/src/main/assets/font/symbols.ttf` is a subset of Google's [Material Symbols Rounded](https://github.com/google/material-design-icons), converted from the [Shrimply SVG catalog](https://github.com/soirihiroka/shrimply/tree/da743556645c1cd0cb1b8f038e91ec12947551b7/editor/crates/ika-icons/catalogs) by `tools/make_icons.py`. The [Apache 2.0 license](app/src/main/assets/font/Material-LICENSE.txt) accompanies the font.
- The portable keyboard uses Nori, Panko and Ika from [Shrimply](https://github.com/soirihiroka/shrimply/tree/da743556645c1cd0cb1b8f038e91ec12947551b7), under GPLv3. See `ui/Cargo.lock` for exact source revisions. Run `cargo tree --locked` in `ui/` for the dependencies of the current target.
