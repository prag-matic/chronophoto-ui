use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::{TabToggleExpandHandler, Tabs};
use crate::components::shared::{ControlSize, ControlSized};
use crate::theme::ChronoAppExt;

/// Visual variant for [`Tabs`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TabsVariant {
    /// Bottom `2px` accent bar indicator along a flush tab strip.
    #[default]
    Line,
    /// `1px`-divided segmented control cells with `surface_selected` fill.
    Segmented,
    /// Flush edge-to-edge `PanePlate` header strip with `1px`-divided cells and `2px` top accent bar.
    Plate,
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
            expanded: true,
            on_change: None,
            on_close: None,
            on_toggle_expand: None,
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

    /// Makes the tab bar collapsible with a flush trailing chevron toggle cell.
    pub fn collapsible(
        mut self,
        expanded: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.expanded = expanded;
        self.on_toggle_expand = Some(Rc::new(on_toggle));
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

#[allow(clippy::too_many_arguments)]
pub(super) fn render_collapse_toggle(
    id: &ElementId,
    expanded: bool,
    is_plate: bool,
    is_line: bool,
    height: Pixels,
    icon_sz: Pixels,
    soft_border: Hsla,
    rtl: bool,
    on_toggle: TabToggleExpandHandler,
    cx: &App,
) -> AnyElement {
    let palette = cx.chrono().palette;
    let toggle_icon = if expanded {
        IconName::ChevronUp
    } else {
        IconName::ChevronDown
    };
    let toggle_label = if expanded {
        "Collapse panel"
    } else {
        "Expand panel"
    };

    div()
        .id((id.clone(), "collapse-toggle"))
        .role(Role::Button)
        .aria_label(toggle_label)
        .w(height)
        .h(height)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .border_color(soft_border)
        .when(rtl, |e| e.border_r_1())
        .when(!rtl, |e| e.border_l_1())
        .when(is_plate, |e| {
            e.bg(palette.chrome_elevated.hsla().opacity(0.5))
                .when(expanded, |d| d.border_b_1())
        })
        .when(is_line && expanded, |e| e.border_b_1())
        .text_color(palette.chrome_muted.hsla())
        .cursor_pointer()
        .hover(move |s| {
            s.bg(palette.surface_hover.hsla())
                .text_color(palette.chrome_text.hsla())
        })
        .on_click(move |_, window, cx| {
            on_toggle(!expanded, window, cx);
        })
        .child(Icon::new(toggle_icon).size(icon_sz))
        .test_support()
        .into_any_element()
}
