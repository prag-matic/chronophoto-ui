use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::*;

use super::Tabs;
use crate::components::shared::{ControlSize, ControlSized};

/// Visual variant for [`Tabs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TabsVariant {
    /// Bottom `2px` accent bar indicator along a flush tab strip.
    #[default]
    Line,
    /// `1px`-divided segmented control cells with `surface_selected` fill.
    Segmented,
}

/// Descriptor for a single tab inside [`Tabs`].
pub struct TabItem<T> {
    /// Value identifying this tab.
    pub value: T,
    /// Display label.
    pub label: SharedString,
    /// Optional leading icon.
    pub icon: Option<Icon>,
    /// Disables activation and keyboard navigation for this tab.
    pub disabled: bool,
    /// Overrides whether this tab displays a close button.
    pub closable: Option<bool>,
}

impl<T> TabItem<T> {
    /// Creates a new enabled [`TabItem`].
    pub fn new(value: T, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            icon: None,
            disabled: false,
            closable: None,
        }
    }

    /// Sets a leading icon from `IconName` or any [`Into<Icon>`].
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Marks this tab as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides whether this tab shows a close button.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = Some(closable);
        self
    }
}

impl<T: Clone + PartialEq + 'static> Tabs<T> {
    /// Creates a new [`Tabs`] container with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            variant: TabsVariant::Line,
            control_size: ControlSize::Md,
            selected: None,
            items: Vec::new(),
            wrap: false,
            closable: false,
            on_change: None,
            on_close: None,
            content: None,
        }
    }

    /// Sets [`TabsVariant::Line`] (default) or [`TabsVariant::Segmented`].
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the currently selected tab value.
    pub fn selected(mut self, value: T) -> Self {
        self.selected = Some(value);
        self
    }

    /// Appends a [`TabItem`].
    pub fn item(mut self, item: TabItem<T>) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`TabItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = TabItem<T>>) -> Self {
        self.items.extend(items);
        self
    }

    /// Wraps overflowing tabs onto multiple rows instead of a horizontal scroll strip.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Enables close buttons on all tabs by default.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Registers a selection-change callback.
    pub fn on_change(mut self, handler: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Registers a tab close callback.
    pub fn on_close(mut self, handler: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Renders an active `Role::TabPanel` below the tab strip for the selected value.
    pub fn content<E: IntoElement>(
        mut self,
        render: impl Fn(&T, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |val, w, cx| {
            render(val, w, cx).into_any_element()
        }));
        self
    }
}

impl<T: Clone + PartialEq + 'static> Styled for Tabs<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: Clone + PartialEq + 'static> ControlSized for Tabs<T> {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}
