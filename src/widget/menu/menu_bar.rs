//! The [`MenuBar`], an iced [`Component`].
use super::DrawPath;
use super::areas::{ItemArea, PanelArea, PathStyle, triangle_contains};
use super::menu_tree::{Item, Menu};
use crate::style::menu_bar::{Catalog, Style, StyleFn};
use crate::widget::{
    CustomLayout,
    anchored::{Anchored, Placement},
    component::{Instance, Slot, forward_widget},
};
use iced_core::{
    Alignment, Element, Event, Length, Padding, Pixels, Point, Rectangle, Size, Vector, Widget,
    mouse, renderer, touch,
};
use iced_widget::{Action, Component, Row, container, opaque, scrollable};
use std::rc::Rc;

/// The default margin around the menus within which the cursor keeps them open.
const DEFAULT_SAFE_BOUNDS_MARGIN: f32 = 50.0;

/// A bar of [`Item`]s, each of which can open a [`Menu`].
///
/// See the [module documentation](super) for how to build one.
#[must_use]
#[allow(missing_debug_implementations)]
pub struct MenuBar<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The [`Component`] that makes up the [`MenuBar`].
    instance: Instance<'a, Bar<'a, Message, Theme, Renderer>, Message, Theme, Renderer>,
}

/// The [`Component`] behind a [`MenuBar`].
struct Bar<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The items in the bar.
    roots: Vec<Node<'a, Message, Theme, Renderer>>,
    /// The space between the items in the bar.
    spacing: Pixels,
    /// The padding around the items in the bar.
    padding: Padding,
    /// The width of the bar.
    width: Length,
    /// The height of the bar.
    height: Length,
    /// Whether clicking an item closes the menus, unless its menu says.
    close_on_item_click: Option<bool>,
    /// Whether clicking outside of the menus closes them, unless the menu says.
    close_on_background_click: Option<bool>,
    /// Whether clicking an item closes the menus, when nothing else says.
    close_on_item_click_global: bool,
    /// Whether clicking outside of the menus closes them, when nothing else says.
    close_on_background_click_global: bool,
    /// The margin around the menus within which the cursor keeps them open.
    safe_bounds_margin: f32,
    /// How the path to the open menus is highlighted.
    draw_path: DrawPath,
    /// The style, shared with the style functions.
    class: Rc<<Theme as Catalog>::Class<'a>>,
}

/// An [`Item`], with its widget kept in a [`Slot`].
struct Node<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The widget of the item.
    slot: Slot<'a, Message, Theme, Renderer>,
    /// The menu the item opens.
    menu: Option<Panel<'a, Message, Theme, Renderer>>,
    /// Whether clicking the item closes the menus.
    close_on_click: Option<bool>,
}

/// A [`Menu`], with the widgets of its items kept in [`Slot`]s.
struct Panel<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The items of the menu.
    items: Vec<Node<'a, Message, Theme, Renderer>>,
    /// The space between the items.
    spacing: Pixels,
    /// The width of the menu.
    width: Length,
    /// The space between the menu and its item.
    offset: f32,
    /// The padding around the items.
    padding: Padding,
    /// Whether clicking one of the items closes the menus.
    close_on_item_click: Option<bool>,
    /// Whether clicking outside of the menus closes them.
    close_on_background_click: Option<bool>,
}

impl<'a, Message, Theme, Renderer> From<Item<'a, Message, Theme, Renderer>>
    for Node<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    fn from(item: Item<'a, Message, Theme, Renderer>) -> Self {
        Self {
            slot: Slot::from_element(item.widget),
            menu: item.menu.map(|menu| Panel::from(*menu)),
            close_on_click: item.close_on_click,
        }
    }
}

impl<'a, Message, Theme, Renderer> From<Menu<'a, Message, Theme, Renderer>>
    for Panel<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    fn from(menu: Menu<'a, Message, Theme, Renderer>) -> Self {
        Self {
            items: menu.items.into_iter().map(Node::from).collect(),
            spacing: menu.spacing,
            width: menu.width,
            offset: menu.offset,
            padding: menu.padding,
            close_on_item_click: menu.close_on_item_click,
            close_on_background_click: menu.close_on_background_click,
        }
    }
}

/// What happens inside a [`MenuBar`].
pub(super) enum Interaction<Message> {
    /// An item produced a message.
    Item(Message),
    /// The cursor entered an item, at this position.
    Enter(Rc<[usize]>, Option<Point>),
    /// The cursor left an item, at this position.
    Exit(Rc<[usize]>, Option<Point>),
    /// The left mouse button was pressed over an item.
    Press(Rc<[usize]>),
    /// The left mouse button was released over an item.
    Release(Rc<[usize]>),
    /// The menu at this depth was laid out at these bounds.
    Panel(usize, Rectangle),
    /// A mouse button was pressed inside a menu, or released.
    Pressed(bool),
    /// A mouse button was pressed outside of the menu at this depth and its item.
    Outside(usize),
    /// The menus deeper than this are closed.
    Truncate(usize),
    /// The cursor left the safe triangle, so the item it went to is opened.
    Settle,
}

impl<Message: Clone> Clone for Interaction<Message> {
    fn clone(&self) -> Self {
        match self {
            Self::Item(message) => Self::Item(message.clone()),
            Self::Enter(path, at) => Self::Enter(Rc::clone(path), *at),
            Self::Exit(path, at) => Self::Exit(Rc::clone(path), *at),
            Self::Press(path) => Self::Press(Rc::clone(path)),
            Self::Release(path) => Self::Release(Rc::clone(path)),
            Self::Panel(depth, bounds) => Self::Panel(*depth, *bounds),
            Self::Pressed(pressed) => Self::Pressed(*pressed),
            Self::Outside(depth) => Self::Outside(*depth),
            Self::Truncate(length) => Self::Truncate(*length),
            Self::Settle => Self::Settle,
        }
    }
}

/// The state of a [`MenuBar`].
#[derive(Debug, Default)]
struct State {
    /// The path to the open menus: the index of the item in the bar, then the
    /// index of the item in each open menu.
    ///
    /// The menu of `path[..=depth]` is the open menu at that depth.
    path: Vec<usize>,
    /// The bounds of the open menus, by depth, once they are laid out.
    panels: Vec<Option<Rectangle>>,
    /// Whether a mouse button is held down after being pressed in a menu.
    is_pressed: bool,
    /// Where the cursor left the item whose menu is open last.
    exit: Option<Point>,
    /// An item the cursor entered while moving towards an open menu, which is
    /// opened once the cursor stops doing that.
    pending: Option<Rc<[usize]>>,
}

impl State {
    /// Closes all the menus.
    fn close(&mut self) {
        *self = Self::default();
    }

    /// Opens the menus along the given path.
    fn open(&mut self, path: &[usize]) {
        if self.path != path {
            self.path = path.to_vec();
            self.panels.truncate(path.len());
            self.exit = None;
        }
        self.pending = None;
    }

    /// Keeps only the menus up to the given length of the path.
    fn truncate(&mut self, length: usize) {
        self.path.truncate(length);
        self.panels.truncate(length);
        self.pending = None;
        self.exit = None;
    }

    /// Whether the given point is between where the cursor left the item at
    /// the end of the path and its menu, so the cursor may be on its way to
    /// the menu.
    fn in_safe_triangle(&self, point: Point) -> bool {
        let (Some(exit), Some(Some(menu))) = (self.exit, self.panels.last()) else {
            return false;
        };

        // The triangle points at the side of the menu facing the item.
        let x = if menu.x >= exit.x {
            menu.x
        } else {
            menu.x + menu.width
        };

        triangle_contains(
            point,
            [
                exit,
                Point::new(x, menu.y),
                Point::new(x, menu.y + menu.height),
            ],
        )
    }
}

impl<'a, Message, Theme, Renderer> MenuBar<'a, Message, Theme, Renderer>
where
    Message: 'static + Clone,
    Theme: 'static + Catalog + container::Catalog + scrollable::Catalog,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'static + iced_core::text::Renderer,
{
    /// Creates a [`MenuBar`] with the given root items.
    pub fn new(roots: Vec<Item<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            instance: Instance::new(Bar {
                roots: roots.into_iter().map(Node::from).collect(),
                spacing: Pixels::ZERO,
                padding: Padding::ZERO,
                width: Length::Fit,
                height: Length::Fit,
                close_on_item_click: None,
                close_on_background_click: None,
                close_on_item_click_global: false,
                close_on_background_click_global: false,
                safe_bounds_margin: DEFAULT_SAFE_BOUNDS_MARGIN,
                draw_path: DrawPath::FakeHovering,
                class: Rc::new(<Theme as Catalog>::default()),
            }),
        }
    }
}

impl<'a, Message, Theme, Renderer> MenuBar<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The [`Component`] behind the [`MenuBar`].
    fn bar(&mut self) -> &mut Bar<'a, Message, Theme, Renderer> {
        self.instance.component_mut()
    }

    /// Sets the width of the [`MenuBar`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.bar().width = width.into();
        self
    }

    /// Sets the height of the [`MenuBar`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.bar().height = height.into();
        self
    }

    /// Sets the spacing of the [`MenuBar`].
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.bar().spacing = spacing.into();
        self
    }

    /// Sets the margin of the safe bounds of the [`Menu`]s in the [`MenuBar`].
    ///
    /// Defines a rectangular safe area that extends each menu's background bounds by a margin.
    /// If the cursor moves outside this area, the menu will be closed.
    pub fn safe_bounds_margin(mut self, margin: f32) -> Self {
        self.bar().safe_bounds_margin = margin;
        self
    }

    /// Sets the draw path option of the [`MenuBar`]
    pub fn draw_path(mut self, draw_path: DrawPath) -> Self {
        self.bar().draw_path = draw_path;
        self
    }

    /// Sets the close on item click option of the [`MenuBar`]
    pub fn close_on_item_click(mut self, value: bool) -> Self {
        self.bar().close_on_item_click = Some(value);
        self
    }

    /// Sets the close on background click option of the [`MenuBar`]
    pub fn close_on_background_click(mut self, value: bool) -> Self {
        self.bar().close_on_background_click = Some(value);
        self
    }

    /// Sets the global default close on item click option
    pub fn close_on_item_click_global(mut self, value: bool) -> Self {
        self.bar().close_on_item_click_global = value;
        self
    }

    /// Sets the global default close on background click option
    pub fn close_on_background_click_global(mut self, value: bool) -> Self {
        self.bar().close_on_background_click_global = value;
        self
    }

    /// Sets the padding of the [`MenuBar`].
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.bar().padding = padding.into();
        self
    }

    /// Sets the style of the [`MenuBar`].
    pub fn style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self
    where
        <Theme as Catalog>::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.bar().class = Rc::new((Box::new(style) as StyleFn<'a, Theme>).into());
        self
    }

    /// Sets the class of the input of the [`MenuBar`].
    pub fn class(mut self, class: impl Into<<Theme as Catalog>::Class<'a>>) -> Self {
        self.bar().class = Rc::new(class.into());
        self
    }
}

forward_widget!(
    impl['a, Message, Theme, Renderer] MenuBar<'a, Message, Theme, Renderer>
        => <Message, Theme, Renderer>
    where [Theme: Catalog]
);

impl<'a, Message, Theme, Renderer> Bar<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
{
    /// The item at the given path.
    fn node(&self, path: &[usize]) -> Option<&Node<'a, Message, Theme, Renderer>> {
        let (first, rest) = path.split_first()?;

        rest.iter()
            .try_fold(self.roots.get(*first)?, |node, index| {
                node.menu.as_ref()?.items.get(*index)
            })
    }

    /// The menu the item at the given path is in.
    fn parent_menu(&self, path: &[usize]) -> Option<&Panel<'a, Message, Theme, Renderer>> {
        self.node(path.split_last()?.1)?.menu.as_ref()
    }

    /// Whether clicking the item at the given path closes the menus.
    fn closes_on_click(&self, path: &[usize]) -> bool {
        let node = self.node(path);
        let menu = self.parent_menu(path);

        node.and_then(|node| node.close_on_click)
            .or_else(|| menu.and_then(|menu| menu.close_on_item_click))
            .or(self.close_on_item_click)
            .unwrap_or(self.close_on_item_click_global)
    }

    /// Whether clicking outside of the open menus closes them.
    fn closes_on_background_click(&self, state: &State) -> bool {
        state
            .path
            .first()
            .and_then(|root| self.roots.get(*root)?.menu.as_ref())
            .and_then(|menu| menu.close_on_background_click)
            .or(self.close_on_background_click)
            .unwrap_or(self.close_on_background_click_global)
    }

    /// The number of menus open along the path.
    fn open_menus(&self, state: &State) -> usize {
        (1..=state.path.len())
            .take_while(|length| {
                self.node(&state.path[..*length])
                    .is_some_and(|node| node.menu.is_some())
            })
            .count()
    }

    /// How many items of the path stay open with the cursor at the given point.
    fn kept_open(&self, state: &State, point: Point, bar: Rectangle) -> Option<usize> {
        if bar.contains(point) {
            return None;
        }

        let open = self.open_menus(state);
        if state.panels.len() < open {
            // A menu that just opened was not laid out yet.
            return None;
        }

        let margin = self.safe_bounds_margin;
        let near = |bounds: &Rectangle| {
            Rectangle {
                x: bounds.x - margin,
                y: bounds.y - margin,
                width: bounds.width + 2.0 * margin,
                height: bounds.height + 2.0 * margin,
            }
            .contains(point)
        };

        let kept = state.panels[..open]
            .iter()
            .rposition(|bounds| bounds.as_ref().is_some_and(near))
            .map_or(0, |depth| depth + 1);

        (kept < state.path.len()).then_some(kept)
    }
}

impl<'a, Message, Theme, Renderer> Component<'a, Message, Theme, Renderer>
    for Bar<'a, Message, Theme, Renderer>
where
    Message: 'static + Clone,
    Theme: 'static + Catalog + container::Catalog + scrollable::Catalog,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'static + iced_core::text::Renderer,
{
    type State = State;
    type Event = Interaction<Message>;

    fn update(
        &self,
        state: &mut State,
        event: Interaction<Message>,
        _renderer: &Renderer,
    ) -> Option<Message> {
        match event {
            Interaction::Item(message) => return Some(message),
            Interaction::Press(path) => {
                state.is_pressed = true;

                // The items in the bar open and close their menus.
                if let [root] = *path {
                    if state.path.first() == Some(&root) {
                        state.close();
                    } else {
                        state.open(&path);
                    }
                }
            }
            Interaction::Release(path) => {
                state.is_pressed = false;

                let is_leaf = self.node(&path).is_some_and(|node| node.menu.is_none());
                if path.len() > 1 && is_leaf && self.closes_on_click(&path) {
                    state.close();
                }
            }
            Interaction::Enter(path, at) => {
                if path.len() == 1 {
                    // Once a menu is open, moving over the bar switches menus.
                    if !state.path.is_empty() {
                        state.open(&path);
                    }
                    return None;
                }

                if !state.path.starts_with(&path[..path.len() - 1]) {
                    return None;
                }

                let leaves_open_menu = state.path.len() >= path.len()
                    && state.path[..path.len()] != *path
                    && self.open_menus(state) >= path.len();

                if leaves_open_menu && at.is_some_and(|at| state.in_safe_triangle(at)) {
                    state.pending = Some(path);
                    return None;
                }

                open_item(self, state, &path);
            }
            Interaction::Exit(path, at) => {
                if state.path == *path {
                    state.exit = at;
                }
            }
            Interaction::Panel(depth, bounds) => {
                if depth < state.path.len() {
                    if state.panels.len() <= depth {
                        state.panels.resize(depth + 1, None);
                    }
                    state.panels[depth] = Some(bounds);
                }
            }
            Interaction::Pressed(is_pressed) => state.is_pressed = is_pressed,
            Interaction::Outside(depth) => {
                if depth == 0 && self.closes_on_background_click(state) {
                    state.close();
                }
            }
            Interaction::Truncate(length) => state.truncate(length),
            Interaction::Settle => {
                if let Some(path) = state.pending.take() {
                    open_item(self, state, &path);
                }
            }
        }

        None
    }

    fn listen(
        &self,
        state: &State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Action<Interaction<Message>> {
        if state.path.is_empty() {
            return Action::none();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonReleased(_))
            | Event::Touch(touch::Event::FingerLifted { .. })
                if state.is_pressed =>
            {
                Action::publish(Interaction::Pressed(false))
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let Some(point) = cursor.observe().position() else {
                    return Action::none();
                };

                if state.pending.is_some() && !state.in_safe_triangle(point) {
                    return Action::publish(Interaction::Settle);
                }

                if state.is_pressed || state.in_safe_triangle(point) {
                    return Action::none();
                }

                self.kept_open(state, point, bounds)
                    .map_or_else(Action::none, |length| {
                        Action::publish(Interaction::Truncate(length))
                    })
            }
            _ => Action::none(),
        }
    }

    fn view(
        &self,
        state: &State,
    ) -> impl iced_widget::Widget<Interaction<Message>, Theme, Renderer> + 'a {
        let roots = self
            .roots
            .iter()
            .enumerate()
            .map(|(index, node)| self.item(node, &Rc::from([index]), state))
            .collect();

        let class = Rc::clone(&self.class);

        container(
            Row::from_vec(roots)
                .spacing(self.spacing)
                .align_y(Alignment::Center),
        )
        .padding(self.padding)
        .width(self.width)
        .height(self.height)
        .style(move |theme: &Theme| {
            let style = Catalog::style(theme, &class);

            container::Style {
                background: Some(style.bar_background),
                border: style.bar_border,
                shadow: style.bar_shadow,
                ..container::Style::default()
            }
        })
    }
}

/// Opens the item at the given path: its menu if it has one, or else it
/// closes the menus of the other items next to it.
fn open_item<Message, Theme, Renderer>(
    bar: &Bar<'_, Message, Theme, Renderer>,
    state: &mut State,
    path: &[usize],
) where
    Theme: Catalog,
{
    if bar.node(path).is_some_and(|node| node.menu.is_some()) {
        state.open(path);
    } else {
        let parent = &path[..path.len() - 1];
        if state.path.len() > parent.len() {
            state.truncate(parent.len());
        }
    }
}

impl<'a, Message, Theme, Renderer> Bar<'a, Message, Theme, Renderer>
where
    Message: 'static + Clone,
    Theme: 'static + Catalog + container::Catalog + scrollable::Catalog,
    <Theme as container::Catalog>::Class<'a>: From<container::StyleFn<'a, Theme>>,
    Renderer: 'static + iced_core::text::Renderer,
{
    /// Builds an item, with its menu next to it if it is open.
    fn item(
        &self,
        node: &Node<'a, Message, Theme, Renderer>,
        path: &Rc<[usize]>,
        state: &State,
    ) -> Element<'a, Interaction<Message>, Theme, Renderer> {
        let is_open = state.path.starts_with(path);
        let depth = path.len() - 1;

        let path_style: PathStyle<'a, Theme> = {
            let class = Rc::clone(&self.class);
            Rc::new(move |theme: &Theme| {
                let style = Catalog::style(theme, &class);
                (style.path, style.path_border)
            })
        };

        let item = ItemArea::new(
            node.slot.lend()._map(Interaction::Item),
            Rc::clone(path),
            is_open,
            self.draw_path,
            path_style,
        );

        let placement = |menu: &Panel<'a, Message, Theme, Renderer>| {
            if depth == 0 {
                Placement::Below(menu.offset)
            } else {
                Placement::Beside(menu.offset)
            }
        };

        match node.menu.as_ref() {
            Some(menu) => {
                let popup = is_open.then(|| opaque(self.menu(menu, path, state)));

                Anchored::new(item, popup, placement(menu))
                    .on_press_outside(Some(Interaction::Outside(depth)))
                    ._boxed()
            }
            None => item._boxed(),
        }
    }

    /// Builds an open menu.
    fn menu(
        &self,
        menu: &Panel<'a, Message, Theme, Renderer>,
        path: &[usize],
        state: &State,
    ) -> Element<'a, Interaction<Message>, Theme, Renderer> {
        let items = menu
            .items
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let path: Rc<[usize]> = path.iter().copied().chain([index]).collect();
                self.item(node, &path, state)
            })
            .collect();

        let class = Rc::clone(&self.class);

        let panel = container(scrollable(equal_width_column(
            items,
            menu.spacing,
            menu.width,
        )))
        .padding(menu.padding)
        .style(move |theme: &Theme| {
            let style = Catalog::style(theme, &class);

            container::Style {
                background: Some(style.menu_background),
                border: style.menu_border,
                shadow: style.menu_shadow,
                ..container::Style::default()
            }
        });

        PanelArea::new(panel, path.len() - 1)._boxed()
    }
}

/// A column of items that are all as wide as the widest of them, or as the
/// given width when it is fixed.
fn equal_width_column<Message, Theme, Renderer>(
    items: Vec<Element<'_, Message, Theme, Renderer>>,
    spacing: Pixels,
    width: Length,
) -> CustomLayout<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    CustomLayout::new(items, move |items, trees, renderer, limits| {
        let width = if let Length::Fixed(width) = width {
            width
        } else {
            let fit = limits.width(Length::Shrink);

            items
                .iter_mut()
                .zip(trees.iter_mut())
                .map(|(item, tree)| {
                    item.layout(tree, renderer, &fit);
                    tree.size.width
                })
                .fold(0.0, f32::max)
        };

        let item_limits =
            iced_core::layout::Limits::new(Size::new(width, 0.0), Size::new(width, f32::INFINITY));

        let mut y = 0.0;
        for (item, tree) in items.iter_mut().zip(trees.iter_mut()) {
            item.layout(tree, renderer, &item_limits);
            tree.translation = Vector::new(0.0, y);
            y += tree.size.height + spacing.0;
        }

        Size::new(width, (y - spacing.0).max(0.0))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_widget::text;

    #[derive(Debug, Clone, PartialEq)]
    enum Message {
        Clicked,
    }

    type TestMenuBar = MenuBar<'static, Message, iced_widget::Theme, ()>;
    type TestBar = Bar<'static, Message, iced_widget::Theme, ()>;

    fn item(label: &'static str) -> Item<'static, Message, iced_widget::Theme, ()> {
        Item::new(text(label))
    }

    fn menu(
        items: Vec<Item<'static, Message, iced_widget::Theme, ()>>,
    ) -> Menu<'static, Message, iced_widget::Theme, ()> {
        Menu::new(items)
    }

    /// File > (Open, Recent > (One, Two)), Edit > (Undo)
    fn menu_bar() -> TestMenuBar {
        TestMenuBar::new(vec![
            Item::with_menu(
                text("File"),
                menu(vec![
                    item("Open"),
                    Item::with_menu(text("Recent"), menu(vec![item("One"), item("Two")])),
                ]),
            ),
            Item::with_menu(text("Edit"), menu(vec![item("Undo")])),
        ])
    }

    fn bar(menu_bar: &TestMenuBar) -> std::cell::Ref<'_, TestBar> {
        menu_bar
            .instance
            .component()
            .expect("the menu bar has not been shown")
    }

    fn interact(
        menu_bar: &TestMenuBar,
        state: &mut State,
        event: Interaction<Message>,
    ) -> Option<Message> {
        Component::update(&*bar(menu_bar), state, event, &())
    }

    fn path(path: &[usize]) -> Rc<[usize]> {
        Rc::from(path)
    }

    #[test]
    fn pressing_an_item_in_the_bar_toggles_its_menu() {
        let menu_bar = menu_bar();
        let mut state = State::default();

        let _ = interact(&menu_bar, &mut state, Interaction::Press(path(&[0])));
        assert_eq!(state.path, [0]);

        let _ = interact(&menu_bar, &mut state, Interaction::Press(path(&[0])));
        assert_eq!(state.path, [] as [usize; 0]);
    }

    #[test]
    fn hovering_the_bar_switches_menus_only_once_one_is_open() {
        let menu_bar = menu_bar();
        let mut state = State::default();

        let _ = interact(&menu_bar, &mut state, Interaction::Enter(path(&[1]), None));
        assert_eq!(state.path, [] as [usize; 0]);

        let _ = interact(&menu_bar, &mut state, Interaction::Press(path(&[0])));
        let _ = interact(&menu_bar, &mut state, Interaction::Enter(path(&[1]), None));
        assert_eq!(state.path, [1]);
    }

    #[test]
    fn hovering_items_opens_and_closes_their_menus() {
        let menu_bar = menu_bar();
        let mut state = State::default();

        let _ = interact(&menu_bar, &mut state, Interaction::Press(path(&[0])));
        let _ = interact(
            &menu_bar,
            &mut state,
            Interaction::Enter(path(&[0, 1]), None),
        );
        assert_eq!(state.path, [0, 1]);

        let _ = interact(
            &menu_bar,
            &mut state,
            Interaction::Enter(path(&[0, 0]), None),
        );
        assert_eq!(state.path, [0]);
    }

    #[test]
    fn clicking_an_item_closes_the_menus_when_asked_to() {
        let menu_bar = menu_bar().close_on_item_click_global(true);
        let mut state = State::default();

        let _ = interact(&menu_bar, &mut state, Interaction::Press(path(&[0])));
        let _ = interact(&menu_bar, &mut state, Interaction::Release(path(&[0, 0])));
        assert_eq!(state.path, [] as [usize; 0]);

        let menu_bar = self::menu_bar();
        let _ = interact(&menu_bar, &mut state, Interaction::Press(path(&[0])));
        let _ = interact(&menu_bar, &mut state, Interaction::Release(path(&[0, 0])));
        assert_eq!(state.path, [0]);
    }

    #[test]
    fn clicking_outside_closes_the_menus_when_asked_to() {
        let menu_bar = menu_bar().close_on_background_click(true);
        let mut state = State::default();

        let _ = interact(&menu_bar, &mut state, Interaction::Press(path(&[0])));
        let _ = interact(&menu_bar, &mut state, Interaction::Outside(0));
        assert_eq!(state.path, [] as [usize; 0]);
    }

    #[test]
    fn messages_of_the_items_are_passed_on() {
        let menu_bar = menu_bar();

        let message = interact(
            &menu_bar,
            &mut State::default(),
            Interaction::Item(Message::Clicked),
        );

        assert_eq!(message, Some(Message::Clicked));
    }

    #[test]
    fn moving_away_from_the_menus_closes_them() {
        let menu_bar = menu_bar();
        let bar = bar(&menu_bar);
        let mut state = State {
            path: vec![0, 1],
            panels: vec![
                Some(Rectangle::new(
                    Point::new(0.0, 30.0),
                    Size::new(100.0, 100.0),
                )),
                Some(Rectangle::new(
                    Point::new(100.0, 60.0),
                    Size::new(100.0, 100.0),
                )),
            ],
            ..State::default()
        };
        let over_bar = Rectangle::new(Point::ORIGIN, Size::new(300.0, 30.0));

        assert_eq!(
            bar.kept_open(&state, Point::new(150.0, 100.0), over_bar),
            None
        );
        assert_eq!(
            bar.kept_open(&state, Point::new(20.0, 20.0), over_bar),
            None
        );
        assert_eq!(
            bar.kept_open(&state, Point::new(20.0, 175.0), over_bar),
            Some(1)
        );
        assert_eq!(
            bar.kept_open(&state, Point::new(500.0, 500.0), over_bar),
            Some(0)
        );

        let _ = state.panels.pop();
        assert_eq!(
            bar.kept_open(&state, Point::new(500.0, 500.0), over_bar),
            None,
            "a menu that was not laid out yet keeps the menus open"
        );
    }

    #[test]
    fn the_safe_triangle_delays_opening_another_item() {
        let menu_bar = menu_bar();
        let mut state = State {
            path: vec![0, 1],
            panels: vec![
                Some(Rectangle::new(
                    Point::new(0.0, 30.0),
                    Size::new(100.0, 100.0),
                )),
                Some(Rectangle::new(
                    Point::new(100.0, 40.0),
                    Size::new(100.0, 100.0),
                )),
            ],
            exit: Some(Point::new(60.0, 60.0)),
            ..State::default()
        };

        let _ = interact(
            &menu_bar,
            &mut state,
            Interaction::Enter(path(&[0, 0]), Some(Point::new(80.0, 58.0))),
        );
        assert_eq!(state.path, [0, 1]);
        assert!(state.pending.is_some());

        let _ = interact(&menu_bar, &mut state, Interaction::Settle);
        assert_eq!(state.path, [0]);
    }
}
