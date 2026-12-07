//! Stateless, pure widget for iced
//use iced_widget::{renderer, style};
pub mod helpers;
#[allow(unused_imports)]
pub use helpers::*;

pub mod overlay;

pub mod common;

pub use common::InnerBounds;

#[cfg(feature = "number_input")]
pub mod number_input;
#[cfg(feature = "number_input")]
pub use number_input::NumberInput;

#[cfg(feature = "color_picker")]
pub mod color_picker;
#[cfg(feature = "color_picker")]
pub use color_picker::ColorPicker;

#[cfg(feature = "date_picker")]
pub mod date_picker;
#[cfg(feature = "date_picker")]
pub use date_picker::DatePicker;

#[cfg(feature = "time_picker")]
pub mod time_picker;
#[cfg(feature = "time_picker")]
pub use time_picker::TimePicker;

#[cfg(feature = "wrap")]
pub mod wrap;
#[cfg(feature = "wrap")]
pub use wrap::Wrap;

#[cfg(feature = "menu")]
pub mod menu;
#[cfg(feature = "menu")]
pub use menu::Menu;

#[cfg(feature = "quad")]
pub mod quad;

#[cfg(feature = "spinner")]
pub mod spinner;
#[cfg(feature = "spinner")]
pub use spinner::Spinner;

#[cfg(feature = "context_menu")]
pub mod context_menu;
#[cfg(feature = "context_menu")]
pub use context_menu::ContextMenu;

#[cfg(feature = "slide_bar")]
pub mod slide_bar;
#[cfg(feature = "slide_bar")]
pub use slide_bar::SlideBar;

#[cfg(feature = "drop_down")]
pub mod drop_down;
#[cfg(feature = "drop_down")]
pub use drop_down::DropDown;

#[cfg(feature = "sidebar")]
pub mod sidebar;
#[cfg(feature = "sidebar")]
pub use sidebar::{Sidebar, SidebarWithContent};

#[cfg(feature = "custom_layout")]
pub mod custom_layout;
#[cfg(feature = "custom_layout")]
pub use custom_layout::CustomLayout;
