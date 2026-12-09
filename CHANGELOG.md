# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `just screenshots [dir]` takes a screenshot of every example with `iced_test`'s `Simulator` and saves them to `images/showcase` (or `dir`), replacing the README images. Each example plays a few steps first, like opening its picker; see `examples/shared/screenshot.rs`. `just` is now part of the Nix dev shell.
- `SlideBar` builder methods for the settings that used to be public fields: `color`, `background`, `border_radius`, `border_width` and `border_color`.
- A `color_palette` example that shows every color in `style::colors`.
- The README shows a screenshot and the run command of every example.

### Removed
- (Breaking) Removed the `badge`, `card`, `tab_bar`, `tabs`, `labeled_frame`, `selection_list`, `typed_input` and `wrap` widgets, plus the `FlushRow` and `FlushColumn` layouts from the `sidebar` feature, along with their features, styles, helpers, examples and tests. Use iced's `row![..].wrap()` / `column![..].wrap()` instead of `Wrap`.
- (Breaking) Removed the deprecated `iced_aw::widgets` alias (use `iced_aw::widget`), the deprecated `NumberInput::content_width` (use `width`), the unused `core::renderer::DrawEnvironment`, the `style::status` and `style::style_state` modules, and `number_input::ModifierState`.
- (Breaking) Removed the `iced_fonts` dependency and its `iced_aw::iced_fonts` re-export: its icon macro does not build against iced master. `iced_aw_font` keeps the same functions (`cancel`, `ok`, `up_open`, `down_open`, `left_open`, `right_open`, and their `advanced_text` versions), now written out in iced_aw.
- (Breaking) Removed `NumberInput::icon`, since iced's `TextInput` no longer has icons.
- (Breaking) Removed `menu::ScrollSpeed` and `MenuBar::scroll_speed`: long menus scroll with iced's `scrollable` now.
- (Breaking) Removed `date_picker::State`, `core::overlay::Position` (layout nodes are gone from iced), and the public overlay types `DatePickerOverlay`, `ContextMenuOverlay`, `TimePickerOverlayButtons` and `ColorPickerOverlayButtons`.
- Dropped the unused `web-time` and `num-format` dependencies.

### Changed
- (Breaking) Updated to iced `0.15.0-dev` at the current `master` (`82c1e9e`), which reworks the widget API:
  - Widgets are placed with `impl Widget`, and iced no longer converts anything into an `Element` with `From`. Every iced_aw widget implements `Widget` itself, so put it straight into `row![]`, `column![]` and the like, or call `.boxed()` (`iced::Widget`) where you need an `Element`. Constructors take `impl Widget` instead of `impl Into<Element>`.
  - Lengths that defaulted to `Shrink` default to `Fit` now, which is what `Shrink` meant before.
  - Load the icon font with `.fonts([ICED_AW_FONT_BYTES])`; `.font(..)` now sets the default font.
  - `CustomLayout`'s layout function lays each child out into its tree, places it by setting the tree's `translation`, and returns the size of the layout, instead of returning a `Node`. It gets slices instead of `Vec`s.
- (Breaking) `DatePicker`, `NumberInput`, `MenuBar` and `Sidebar` are now iced `Component`s: they keep their own state and turn their events into your messages, and they are built from iced's own widgets. They still work like any other widget.
  - `DatePicker`: the calendar shows in a popup over the underlay, which keeps the month you browse to and the keyboard focus until it closes; the OK and Cancel buttons are iced buttons. It is generic over the renderer, and `Message`, `Theme` and the renderer must be `'static`. Days are picked when the mouse button is released rather than pressed, cells are sized to fit the widest day, and the `date_picker` feature now enables `custom_layout`.
  - `NumberInput`: a stock `text_input` with stock step buttons, which only lets through text that makes a number within its bounds. The buttons step the value when the mouse button is released rather than pressed and can show a hovered style, and the mouse wheel only steps the value while the cursor is over the input.
  - `MenuBar`: the open menus are popups of stock widgets next to their items. Clicking an item in the bar opens or closes its menu; once one is open, hovering the bar switches menus and hovering an item opens its menu; the safe triangle, `safe_bounds_margin`, `draw_path` and the close on click options work as before. Menus too long for the window scroll. A menu opens below its item in the bar, or beside its item in a menu, on the left when there is no room on the right. `Item::new`, `Item::with_menu` and the menu macros take `impl Widget`, messages must be `Clone + 'static`, and the `menu` feature now enables `custom_layout`.
  - `Sidebar` and `SidebarWithContent`: a tab is selected when the mouse button is released rather than pressed, `get_active_tab_id` returns the id instead of a reference to it, and the `sidebar` feature now enables `custom_layout`.
  - They need a theme that supports the styling of the iced widgets they use (`button`, `text`, `text_input`, `container`, `scrollable`), which `iced::Theme` does.
- (Breaking) `SlideBar` is built from iced's `slider` and `container`. Its settings are set with builder methods instead of public fields, the public `update`, `draw` and `State` items are gone, and values must implement `num_traits::AsPrimitive<f64>` (instead of `Into<f64>`). While hovered it now also responds to the mouse wheel and the Up/Down arrow keys, like iced's slider.
- (Breaking) Every style module now has its own `Status` and `StyleFn`, like iced's widgets, instead of sharing `style::Status` and `style::StyleFn`. Each `Status` only has the states its widget uses:
  - `date_picker`, `time_picker`, `color_picker`: `Active`, `Selected`, `Hovered`, `Focused`.
  - `number_input`: `Active`, `Hovered`, `Pressed`, `Disabled`.
  - `sidebar`: `Active` (a tab that is not selected), `Hovered`, `Selected`. This used to be `Disabled`, `Hovered` and `Active`, so custom sidebar styles need their statuses renamed.
  - `menu_bar` and `context_menu` styles no longer take a status at all: their style functions are `Fn(&Theme) -> Style`.
- `TimePicker`, `ColorPicker`, `ContextMenu` and `DropDown` keep working as before on the new iced; their popups now draw above everything under them.
- `Spinner` now derives its position from the time since it started, so it no longer drifts.
- CI is one `CI` workflow, run on pull requests and on pushes to `main`. Its Linux jobs run in the `redhawk76/rust` image. Besides the tests on Linux, Windows and macOS, on stable Rust only, it fails on clippy warnings (with every feature, with none, and with each feature on its own) and on rustdoc warnings, and it builds the Nix dev shell when the flake changes. Pull requests that only touch docs or images skip the Rust checks. Its "All checks pass" job is required before merging into `main`.

### Fixed
- `InnerBounds::Padding` computed the inner height from the outer width.
- The `menu_test` example did not compile, because newer iced requires messages to implement `Debug`.
- `cargo run --example menu --features menu` failed, because the example also needs `quad`; it now requires both. `dropdown_pos` now declares that it needs `drop_down`.
- The Nix dev shell's `comet` (0.14.0) could not talk to the examples built on iced master. It now builds the comet revision iced master asks for, against an iced commit with the same debugging protocol, since the one comet pins is gone from GitHub.
- The flake now trusts every key the `iced-aw` Cachix cache signs with, so Nix stops ignoring the paths it serves with devenv's signature.
- `DatePicker` reported the positions of its day numbers one row off, so tests that clicked a day by its number clicked a different day.
- The OK and Cancel buttons of the `ColorPicker`, `DatePicker` and `TimePicker` were drawn dimmed, as if disabled, and never showed their hovered style, because they were rebuilt for every frame ([#454](https://github.com/iced-rs/iced_aw/issues/454)).
- `NumberInput` no longer overflows, which panicked in debug builds, when its bounds leave no room to step, like `0..=0` for an unsigned value ([#446](https://github.com/iced-rs/iced_aw/issues/446)), when it steps near the end of its type, or when its range is wider than its type can hold, like `-100..=100` for an `i8` or an unbounded `i32`.
- `ContextMenu` did not open when its child was scaled or moved with a `float`, because iced hands the cursor to the floated child instead ([#439](https://github.com/iced-rs/iced_aw/issues/439)). It now opens on right clicks on the floated child, draws its menu above it, and keeps clicks on the menu from reaching the child under it. A floated child stays visible while the menu is open.
- Dragging a `ColorPicker` bar or area past its edge reset that value to 0, and the last pixel was just short of the maximum, so colors like `#FF0000` could hardly be picked ([#443](https://github.com/iced-rs/iced_aw/issues/443)). Past an edge, the cursor now counts as on it. The picker also keeps its HSV color itself, so the hue no longer resets when the color turns gray or black, and no longer drifts while the saturation is dragged.

## [0.14.0] - 2026-04-27

### Fixed
- context menu overlay bounds for #363 @ugniussle
- (Breaking) (context_menu): fix issue with overlay buttons always being disabled @rokcej
- (menu): clamp Menu width to available viewport width (issue #412)
- (context_menu): request redraw when showing/hiding context menu
- (menu): safe triangle behavior for nested menus @zao111222333

## [0.13.1] - 2026-02-26

### Fixed
- Context Menu Render location.
- Panic when using Sidebar in Flexable layout
- Panic when using Tabs in Flexable layout

### Changes
- Add tab border radius to tab bar style
- Add real-time color change callback to ColorPicker

## [0.13.0] - 2025-12-08

### Changes
- (Breaking) Updated to Iced 0.14.0.
- Removed Grid please see Iced grid instead.

## [0.12.2] - 2025-03-02
### Fixed
- drop_down overlay translation @JL70.

## [0.12.1] - 2025-02-25
### Fixed
- NumberInput Panic when set to min or maxium numbers.


## [0.12.0] - 2025-02-07
### Changes
- Adding relevant method from TextInput to TypedInput and NumberInput @Ultraxime
- (Breaking) NumberInput needs Clone and not Copy
- Add map support to GridRow @mytdragon

### Fixed
- Any character can be input in NumberInput as long as it stays a valid input
- NumberInput works properly with Grid
- (Breaking) content_width removed from NumberInput
- Adding proper support to excluded bounds in NumberInput
- Index out of range panics in menu @andrewdavidmackenzie
- selection_list now follows set theme @TheSpartaPT

## [0.11.0] - 2024-09-19
### Changes
- (Breaking) Removed Fonts and replaced with iced_fonts.

## [0.10.0] - 2024-09-18

### Added
- Typed Input @Ultraxime

### Changes
- (Breaking) Migrated Widgets to Widget folder to mimic Iced @Ultraxime
- (Breaking) Add text::Wrapping support @edwloef
- (Breaking) Iced 0.13.0 upgrades.
- (Breaking) Split removed in favor of Iced pane grid
- (Breaking) Modal and Floating element removed in favor of Iced Stack.
- (Breaking) Segmented Button Removed use iced button.
- (Breaking) cupertino Removed as we are not going to support these anymore.

## [0.9.3] - 2024-05-08

### Fixed

- pub mod required being renamed to pub mod bootstrap via cfg.

## [0.9.2] - 2024-05-08

### Fixed

- missing Bootstrap

## [0.9.1] - 2024-05-07

### Added

- ability to disable scroll events for NumberInput. @airblast-dev

### Fixed

- number input over/underflow when T is set to Max and Min and T is signed.

## [0.9.0] - 2024-05-07

### Added

- font loading example @Redhawk18
- Add font size to date_picker @Strosel

### Changed

- Replace Length with impl Into<Length> in width/height APIs @TitouanReal
- use bounds directly for segmented_button @spamviech
- Updated bootstrap fonts @RedHawk.
- Migrated SF_UI fonts under extended fonts type removing cupertino feature requirement to use them.

### Fixed

- number input over/underflow @TitouanReal
- Numberinput fixes & shortcut support @the-marenga
- hide all fill_quad-calls behind intersects(viewport) or width/height>0 checks @spamviech
- add missing set_active_tab @spamviech
- button doesn't highlight when it is hovered @Sherlock-Holo
- broken grid generic parameters @Exidex
- nerd font not being loaded by using font family name @Redhawk18
- font Icon enums @Redhawk18
- modal overlay fixed
- fixed tabs

## [0.8.0] - 2024-02-24

### Added

- Tab bar now follows native iced theme @Redhawk.
- Added nerd fonts @RedHawk
- Slider Bar widget.
- DropDown Widget @wiiznokes.

### Changed

- Updated `Menu` @latidoremi.
- Updated to latest iced 0.12.0.
- Updated bootstrap fonts @RedHawk.
- Updated to support latest winit changes for input.

### Fixed

- Tabs Icons and text not rendering correctly.
- use_24h not working on time picker.
- Tabs content offset not taking into consideration the Tabs height.
- Grid not rendering and aligning correctly.
- Floating Element now can use other overlay widgets inside its content.

## [0.7.0] - 2023-08-30

### Added

- DynamicHeight to menu bar @latidoremi .
- [Breaking] Custom Style Options for all widgets.
- Align Option for modal @wiiznokes .
- width setting to `NumberInput`.`

### Changed

- Changed current width to content_width for `NumberInput`.
- (Breaking) Removed `Icon_text`, Use `Iced::widget::Text` instead.

### Fixed

- TabBars hieght issue within container.
- number input buttons not rendering correctly when they are oversized.
- Fixed SFUIRounded family name to be correct.
- number input scrolling to be  normal scrolling instead of inversed scrolling @Redhawk18.

## [0.6.0] - 2023-07-28

### Added

- Selection List now will clear Selected if a new Item is added to the same ID location as the last and its Hash is different.
- Manual Override will always be used over the internal selected if set to Some(). If the # doesn't exist it defaults Selected to None.
- Added Helper functions for Widgets.

### Changed

- Breaking Selection List now Takes in Font and Manual Selected override on new_with.
- Breaking Selection list Message Type is now Name((usize, T)) for on_select.
- Upgraded to Latest Iced 0.10.0.
- Depreciating Older Versions of Iced_aw.
- Switched lazy_static to OnceCell

### Fixed

- Floating Element Position is corrected. Original position issue was due to Center_x containing both X and Width/2.
