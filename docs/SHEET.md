# Bottom sheet

Use a bottom sheet for a focused task such as choosing filters. The sheet is a modal with a spring-driven entrance and exit. It follows a downward drag on its header and springs back when released early.

```rust
use temivu::{Sheet, Theme};

fn filters(ui: &mut egui::Ui, theme: &Theme, open: &mut bool) {
    Sheet::new(egui::Id::unique("filters"), "Filters", theme)
        .description("Choose which items are shown.")
        .show(ui.ctx(), open, |ui| {
            if ui.button("Apply filters").clicked() {
                ui.close();
            }
        });
}
```

## Layout

The header is shared by both layouts: a large, left-aligned semibold title (27 pt compact, 26 pt desktop) with the description directly underneath, and a round floating close button (44 pt compact, 40 pt desktop) at the top-right. The close button draws an X icon and exposes the accessible label `Close`. It is a focusable button, so Enter or Space dismisses the sheet as well as a click. When the context has a `Glass` material, the close button uses that glass; otherwise it uses the theme's secondary surface with a subtle border.

- **Compact (touch):** the sheet spans the full width, sits flush on the bottom edge, and rounds only its top corners (30 pt), like a share sheet. There is no visible drag grip and no bottom dismiss footer. Content begins below the header without a separator, so it can hold inner cards or rows directly.
- **Desktop:** the sheet is a responsive floating panel with 28 pt corners on all sides, side and bottom insets, and a default maximum width of 560 points. It keeps the same header design.

The layout is chosen automatically: touch themes or windows narrower than 600 points use the compact layout. Use `Sheet::input_mode` to select a layout explicitly. `Sheet::max_width` caps the width; the compact sheet is full-width by default, while the desktop panel defaults to 560 points and is always clamped to the window. `Sheet::frame` replaces the default corners, padding, colors and shadow entirely.

Long content scrolls between the fixed header and the bottom edge. The sheet reserves space for its header and margins so the content area never pushes the header off screen.

## Motion

The default transition is `LiquidStyle::tide()`: a Bloom-style reveal that travels up from the bottom edge while scaling from 0.95 to 1. Use `Sheet::motion` to override it, for example with `LiquidStyle::bloom()`. A `LiquidStyle::set_context_default(...)` also applies unless `Sheet::motion` overrides it. Pearl is the centered dialog reveal; on a bottom-anchored sheet the bottom travel still wins, so use a bottom-travel style here.

```rust
use temivu::{LiquidStyle, Sheet, Theme};

fn settings(ui: &mut egui::Ui, theme: &Theme, open: &mut bool) {
    Sheet::new(egui::Id::unique("settings-sheet"), "Settings", theme)
        .motion(LiquidStyle::bloom())
        .show(ui.ctx(), open, |ui| {
            ui.label("Sheet content");
        });
}
```

Reduced motion snaps the entrance, exit and drag spring-back instead of animating them.

## Dismissal and focus

The close button, a downward drag on the header, Escape, a backdrop click when enabled, and `ui.close()` all dismiss the sheet. Drag and close share the header without conflicting: the drag zone stops at the close button, so pressing or dragging over the close control never moves the sheet. A drag only dismisses once it passes the threshold; a shorter drag springs back to the resting position. Use `Sheet::dismiss_button(false)` to hide the close button and `Sheet::barrier_dismissible(false)` to keep a backdrop click from dismissing.

The sheet traps keyboard focus, exposes a modal dialog role, and restores the previous focus after a normal dismissal. Use a stable `Id` and call `show` every frame, including while closed, so the exit transition can finish and focus can be restored.
