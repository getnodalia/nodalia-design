# nodalia-splash

The loading banner of the Nodalia egui apps (Engineering and Creator suites): the window opens at
once with the app's portrait, name, version and a progress line while the heavy start-up work runs
on a worker thread. Apps offer a "Show the loading banner" switch in Preferences
(`preference::set_enabled`); `main` reads it with `preference::enabled` before the window exists.

- `Loader::spawn(ctx, |progress| ...)` runs the preparation off the UI thread; a panic comes back as
  an error, never a crash.
- `Splash::ui` draws the banner over the whole window each frame until `Loader::poll` answers.
- `Colors::new(window, card, text, muted, accent, track)` takes the app's palette, so the banner
  follows light, dark and the accent.
- `Splash::with_backdrop_jpeg` (feature `jpeg`) puts an openly licensed picture about the app's trade
  in a rounded island beside the name, cropped around its centre and never tinted, and `with_credit`
  names it under the progress line. The picture lives in the app's repository with its attribution
  row. In a window narrower than 640 pt the picture goes above the name.
- The name is set in Sora SemiBold (Latin letters only, `crate/fonts`, OFL-1.1) whatever fonts the
  app uses; the rest of the text follows the app.
- `Boot::start(ctx, splash, prepare, build)` (feature `boot`) is the whole thing as an `eframe::App`:
  banner on the first frame, `prepare` on a worker thread, `build` on the UI thread behind the banner,
  then the app itself. Add the `glow` feature when the app's eframe has it. Before the hand-over
  `Boot` draws the app's first frames under the banner, so shaders, glyphs and pictures are built
  before the first click; input is not passed on while it does.
- `Splash::with_home(settings_dir, settings_files, language)` adds what needs the settings folder.
  The banner stays at least as long as Preferences says (`preference::set_stay`, choices in
  `preference::STAYS`, wording in every app language from `texts(language)`). After two launches in a
  row that never finished, it asks whether to open normally or with the default settings; the files
  named are renamed to `*.before-reset`, never deleted, and the app starts again. `start_times(dir)`
  returns how long the last 20 launches took. A launch counts as good once the app has run five
  seconds or the window is closed.
- `NODALIA_SPLASH_HOLD_MS=3000` keeps the banner up to take its picture; `NODALIA_SPLASH_TIMING=1`
  prints when the first frame and the app appeared.

The crate is standalone (own workspace) and follows the egui version the apps pin.
