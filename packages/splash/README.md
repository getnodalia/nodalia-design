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

The crate is standalone (own workspace) and follows the egui version the apps pin.
