# Adaptive layout

Temivu measures the space a parent egui `Ui` supplies in logical points, up to the viewport's safe-area size. Use the same constraints in a whole page, sidebar, dialog, or nested panel. Viewport insets come from the host's egui input, including when a browser or platform supplies its safe area.

## Choosing a layout

- `LayoutConstraints::read(ui).classify(breakpoints)` lets the host choose navigation and pane presentation at window or container boundaries. Keep route and selection state outside these branches so a resize retains the active destination.
- `AdaptiveGrid` chooses the largest number of columns that fit the minimum column width and spacing, then distributes the available width. A narrow parent gets one column. Each cell receives a bounded `Ui`. Stable IDs follow item indices across rows and preserve state as columns reflow.
- `LayoutConstraints::centered` constrains a page to a readable width inside a vertically stacked parent. It reserves the full measured width and the actual content height.
- The `adaptive-taffy` feature provides measured Flexbox, Grid and Block through `adaptive::taffy`, with the matching `egui_taffy` re-export. Use it when intrinsic widget sizes or spanning tracks determine placement. The equal-column grid is single pass and needs no additional dependency.

## Research and integration

| System | Behavior used in Temivu |
| --- | --- |
| Material 3 Adaptive | `WindowAdaptiveInfo` exposes window size to the host and `PaneScaffoldDirective` uses it alongside display features to decide pane counts and spacing. Temivu exposes width classification for navigation policy and lets panels reflow inside their own constraints. [Adaptive apps guide](https://developer.android.com/develop/adaptive-apps/guides/get-started-with-adaptive-apps) · [AndroidX pane directive](https://android.googlesource.com/platform/frameworks/support/+/c3b27b45aca3ece96f15460e56b10a237d487ee3/compose/material3/adaptive/adaptive-layout/src/commonMain/kotlin/androidx/compose/material3/adaptive/layout/PaneScaffoldDirective.kt) |
| Taffy | The tree solver takes known sizes and available space, calls the host's measurement function for leaves, and returns size and position for each node. The `adaptive-taffy` feature pins egui_taffy 0.16.0 for egui 0.37 and uses its Taffy 0.15.1 dependency. [Taffy source](https://github.com/DioxusLabs/taffy) · [Measurement API](https://docs.rs/taffy/0.15.1/taffy/struct.TaffyTree.html#method.compute_layout_with_measure) |
| egui_taffy 0.16 | The adapter records leaf sizes from egui, caches nodes by ID, and can request an additional egui pass if the solved geometry changes. Temivu supplies a definite parent width and content-driven height. Showcase uses Flexbox with wrapping for the variable-width Vesper action controls. [egui_taffy source](https://docs.rs/crate/egui_taffy/0.16.0/source/src/lib.rs) · [Setup and examples](https://github.com/PPakalns/egui_taffy) |
| Flutter | `BoxConstraints` and `LayoutBuilder` let the parent drive sizing and layout choices. `Flexible` and `Expanded` allocate remaining space, `Wrap` starts a new row when needed, and `SafeArea` applies host insets. Temivu follows the same parent-first approach with bounded child UIs, a grid that reflows, and access to egui's safe viewport. [Layout constraints](https://docs.flutter.dev/ui/layout/constraints) · [LayoutBuilder source](https://github.com/flutter/flutter/blob/main/packages/flutter/lib/src/widgets/layout_builder.dart) · [SafeArea source](https://github.com/flutter/flutter/blob/main/packages/flutter/lib/src/widgets/safe_area.dart) |

## Equal columns and scroll resistance

```rust
use temivu::{AdaptiveGrid, LayoutConstraints, Theme, effects::SpringOverscroll};

fn show(ui: &mut egui::Ui, theme: &Theme, captions: &[&str]) {
    SpringOverscroll::default().show(ui, "gallery-scroll", egui::ScrollArea::vertical(), theme.motion, |ui| {
        LayoutConstraints::centered(ui, "gallery", 1040.0, |ui| {
            AdaptiveGrid::new(220.0).max_columns(3).show(ui, "cards", captions.len(), |ui, i| {
                ui.label(captions[i]);
            });
        });
    });
}
```

The minimum column width controls reflow. A widget smaller than that single-column width can wrap text or adapt its own controls by reading its child's width. Custom paint stays clipped to its cell. Pass `show_viewport` for virtual content that needs the displayed viewport. Overscroll uses a progressively increasing resistance, with a default visual cap of 8.5% of the viewport per axis and at most 48 points. The underlying `ScrollArea` handles ordinary scrolling and spring-back.

In wrapping egui rows, a Temivu button moves to the next line as a unit when its label fits on a fresh line. Labels wider than the row wrap within their button.

## Measured wrapping with Taffy

```rust
# #[cfg(feature = "adaptive-taffy")]
fn actions(ui: &mut egui::Ui) {
    use temivu::adaptive::{self, egui_taffy::{TuiBuilderLogic, taffy}};

    let id = ui.make_persistent_id("actions");
    adaptive::taffy(ui, id).style(taffy::Style {
        flex_wrap: taffy::FlexWrap::Wrap,
        ..Default::default()
    }).show(|tui| {
        for title in ["Open", "Share preview", "Save changes"] {
            tui.id(title).ui(|ui| { let _ = ui.button(title); });
        }
    });
}
```

Choose stable IDs for the tree and its leaves. Supply a minimum or intrinsic width for custom widgets that wrap during measurement. Showcase measures text and control padding so its Vesper action row wraps whole controls. The solver can run another UI pass to measure changes. Handle actions through widget responses and keep expensive side effects outside sizing passes. Check your layout inside a narrow parent as well as a narrow window.
