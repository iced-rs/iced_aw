# Iced - Additional Widgets

[![Documentation](https://docs.rs/iced_aw/badge.svg)](https://docs.rs/iced_aw)
[![Crates.io](https://img.shields.io/crates/v/iced_aw.svg)](https://crates.io/crates/iced_aw)
[![License](https://img.shields.io/crates/l/iced_aw.svg)](https://github.com/iced-rs/iced/blob/master/LICENSE)
[![Discord Server](https://img.shields.io/discord/628993209984614400?label=&labelColor=6A7EC2&logo=discord&logoColor=ffffff&color=7389D8)](https://discord.gg/3xZJ65GAhd)

This crate contains additional widgets for the GUI library [Iced](https://github.com/hecrj/iced).

Every widget is hidden by a feature gate. This allows you to cherry pick the widgets you actually need.

## Usage

Include `iced_aw` as a dependency in your `Cargo.toml`:

```toml
[dependencies]
iced = "0.15.0"
iced_aw = { version = "0.15.0", features = ["full"] }
```

## Versioning

| `iced` version | `iced_aw` version |
| -------------- | ----------------- |
| 0.13           | 0.12              |
| 0.14           | 0.13, 0.14        |
| 0.15           | 0.15              |

## Widgets

Every screenshot below is taken from one of the [examples](./examples). Each section shows the command that runs its examples.

<!-- The screenshots are taken with `just screenshots`, see the justfile. -->

### Color Picker

<div align="center">

![Color Picker showcase](./images/showcase/color_picker.png)
</div>

Please take a look into our [example](./examples/color_picker.rs) on how to use color pickers:

```sh
cargo run --example color_picker --features "color_picker iced/smol"
```

Enable this widget with the feature `color_picker`.

### Date Picker

<div align="center">

![Date Picker showcase](./images/showcase/date_picker.png)
</div>

Please take a look into our [example](./examples/date_picker.rs) on how to use date pickers:

```sh
cargo run --example date_picker --features date_picker
```

Enable this widget with the feature `date_picker`.

### NumberInput

Just like TextInput, but only for numbers.

<div align="center">

![NumberInput showcase](./images/showcase/number_input.png)
</div>

Please take a look into our examples on how to use number inputs: [number_input](./examples/number_input.rs), and [widget_id_return](./examples/widget_id_return) for several inputs that tell which one changed:

```sh
cargo run --example number_input --features number_input
cargo run --example widget_id_return --features number_input
```

Enable this widget with the feature `number_input`.

*This widget does currently not support web*

### Time Picker

<div align="center">

![Time Picker showcase](./images/showcase/time_picker.png)
</div>

Please take a look into our [example](./examples/time_picker.rs) on how to use time pickers:

```sh
cargo run --example time_picker --features time_picker
```

Enable this widget with the feature `time_picker`.

### Menu

<div align="center">

![Menu showcase](./images/showcase/menu.gif)

![Nested menus](./images/showcase/menu.png)

![A simple menu bar](./images/showcase/menu_test.png)
</div>

Please take a look into our examples on how to use menus: [menu](./examples/menu.rs) shows off most features, and [menu_test](./examples/menu_test.rs) is a minimal menu bar:

```sh
cargo run --example menu --features "menu quad"
cargo run --example menu_test --features menu
```

Enable this widget with the feature `menu`.

You might also want to enable the feature `quad` for drawing separators.

### Slide Bar

<div align="center">

![Slide Bar showcase](./images/showcase/slide_bar.png)
</div>

Please take a look into our [example](./examples/slide_bar.rs) on how to use slidebars:

```sh
cargo run --example slide_bar --features slide_bar
```

Enable this widget with the feature `slide_bar`.

### Context Menu

<div align="center">

![Context Menu showcase](./images/showcase/context_menu.png)
</div>

Please take a look into our [example](./examples/context_menu.rs) on how to use context menus:

```sh
cargo run --example context_menu --features context_menu
```

Enable this widget with the feature `context_menu`.

### Drop Down Menu

<div align="center">

![Drop Down showcase](./images/showcase/drop_down.png)

![Drop downs in every alignment](./images/showcase/drop_down_test.png)

![A drop down next to other widgets](./images/showcase/dropdown_pos.png)
</div>

Please take a look into our examples on how to use drop downs: [drop_down](./examples/drop_down.rs), [drop_down_test](./examples/drop_down_test.rs) for every alignment, also inside a scrollable, and [dropdown_pos](./examples/dropdown_pos.rs):

```sh
cargo run --example drop_down --features drop_down
cargo run --example drop_down_test --features drop_down
cargo run --example dropdown_pos --features drop_down
```

Enable this widget with the feature `drop_down`.

### Sidebar

<div align="center">

![Sidebar showcase](./images/showcase/sidebar.png)
</div>

Please take a look into our [example](./examples/side_bar) on how to use Sidebar:

```sh
cargo run --example side_bar --features "sidebar iced/image"
```

Enable Sidebar with the feature `sidebar`.

### Spinner

<div align="center">

![Spinner showcase](./images/showcase/spinner.gif)
</div>

Please take a look into our [example](./examples/spinner.rs) on how to use spinners:

```sh
cargo run --example spinner --features spinner
```

Enable this widget with the feature `spinner`.

### Custom Layout

Places its children with a function you give it.

<div align="center">

![Custom Layout showcase](./images/showcase/custom_layout.png)
</div>

Please take a look into our [example](./examples/custom_layout.rs), which centers a widget between two others:

```sh
cargo run --example custom_layout --features custom_layout
```

Enable this widget with the feature `custom_layout`.

### Color palette

This crate adds a predefined color palette based on the [CSS color palette](https://www.w3schools.com/cssref/css_colors.asp), in `iced_aw::style::colors`.

<div align="center">

![Color palette showcase](./images/showcase/color_palette.png)
</div>

Please take a look into our [example](./examples/color_palette.rs), which shows every color:

```sh
cargo run --example color_palette
```

The color palette needs no feature.
