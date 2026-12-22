# nodalia-caption

Minimize, maximize and close buttons in Windows' own style, drawn by the app at the right end of
its header, so a Windows window has one bar like it does on macOS. macOS keeps its traffic lights
and Linux keeps NDL's round controls; this crate draws nothing to replace either.

```rust
let viewport = if nodalia_caption::WANTED { viewport.with_decorations(false) } else { viewport };
// In the header, reserving `nodalia_caption::WIDTH` at its right end:
if nodalia_caption::WANTED {
    for command in nodalia_caption::show(ui, bar, labels) {
        ui.ctx().send_viewport_cmd(command);
    }
}
```

On Windows, `show` also keeps the undecorated window free of the caption frame winit leaves on it
(which drew the content about 30 px low on some systems) and answers the maximize button as the
system's own, so hovering it opens Snap Layouts. The app still supplies the drag area and the
resize zones, as it does for NDL's controls on Linux.
