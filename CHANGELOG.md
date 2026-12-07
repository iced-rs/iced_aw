# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Removed
- (Breaking) Removed the `badge`, `card`, `tab_bar`, `tabs`, `labeled_frame`, `selection_list` and `typed_input` widgets along with their features, styles, helpers, examples and tests. `TypedInput` now lives on only as a private implementation detail of `NumberInput`.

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
