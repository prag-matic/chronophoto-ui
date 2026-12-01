//! `0px` `PopupMenu`, [`ChronoContextMenuExt`], and [`ChronoDropdownMenu`] for `Selectable`
//! `GridBoxedButton` and `GridCellButton` triggers.

use std::rc::Rc;

use gpui_kit::base::Selectable;
use gpui_kit::component::menu::{ContextMenu, ContextMenuExt};
use gpui_kit::*;

pub use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};

use crate::components::actions::{GridBoxedButton, GridCellButton};
use crate::components::overlays::{Popover, PopoverAlign};
use crate::components::shared::LayerPriority;

type MenuBuilder = Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;
type OpenChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Returns the [`LayerPriority`] for a submenu at `depth` (`LayerPriority::POPUP + depth`).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::menus::submenu_layer_priority;
/// use chronophoto_ui::components::shared::LayerPriority;
///
/// assert_eq!(submenu_layer_priority(0), LayerPriority::POPUP);
/// assert_eq!(submenu_layer_priority(2), LayerPriority::POPUP + 2);
/// ```
pub const fn submenu_layer_priority(depth: usize) -> usize {
    LayerPriority::POPUP + depth
}

/// Extension trait adding a `0px`-synced Chronophoto context menu to any `InteractiveElement`.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::menus::{ChronoContextMenuExt, PopupMenuItem};
///
/// let el = div().id("ctx-target").chrono_context_menu(|menu, _, _| {
///     menu.item(PopupMenuItem::new("Inspect"))
/// });
/// let _ = el;
/// ```
pub trait ChronoContextMenuExt: InteractiveElement + ParentElement + Styled + Sized {
    /// Attaches a right-click / long-press [`PopupMenu`] styled to `ChronoTheme` `0px` tokens.
    #[track_caller]
    fn chrono_context_menu(
        self,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> ContextMenu<Self> {
        self.context_menu(f)
    }
}

impl<E: InteractiveElement + ParentElement + Styled + Sized> ChronoContextMenuExt for E {}

/// Dropdown menu trait implemented for [`GridBoxedButton`] and [`GridCellButton`].
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::actions::GridBoxedButton;
/// use chronophoto_ui::components::menus::{ChronoDropdownMenu, PopupMenuItem};
///
/// let btn = GridBoxedButton::new("actions-btn")
///     .label("ACTIONS")
///     .dropdown_menu(|menu, _, _| menu.item(PopupMenuItem::new("Export")));
/// let _ = btn;
/// ```
pub trait ChronoDropdownMenu: Styled + Selectable + IntoElement + 'static {
    /// Returns the element ID used to key the dropdown popover state.
    fn menu_trigger_id(&self) -> ElementId;

    /// Attaches a [`PopupMenu`] anchored below the trigger's leading edge (RTL-aware).
    fn dropdown_menu(
        self,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> ChronoDropdownMenuPopover<Self> {
        let id = self.menu_trigger_id();
        ChronoDropdownMenuPopover {
            id: ElementId::from((id, "dropdown")),
            align: PopoverAlign::BottomStart,
            anchor_override: None,
            trigger: self,
            builder: Rc::new(f),
            on_open_change: None,
        }
    }

    /// Attaches a [`PopupMenu`] with an explicit [`Anchor`].
    fn dropdown_menu_with_anchor(
        self,
        anchor: impl Into<Anchor>,
        f: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> ChronoDropdownMenuPopover<Self> {
        let id = self.menu_trigger_id();
        ChronoDropdownMenuPopover {
            id: ElementId::from((id, "dropdown")),
            align: PopoverAlign::BottomStart,
            anchor_override: Some(anchor.into()),
            trigger: self,
            builder: Rc::new(f),
            on_open_change: None,
        }
    }
}

impl ChronoDropdownMenu for GridBoxedButton {
    fn menu_trigger_id(&self) -> ElementId {
        self.element_id()
    }
}

impl ChronoDropdownMenu for GridCellButton {
    fn menu_trigger_id(&self) -> ElementId {
        self.element_id()
    }
}

/// [`Popover`]-hosted [`PopupMenu`] returned by [`ChronoDropdownMenu::dropdown_menu`].
#[derive(IntoElement)]
pub struct ChronoDropdownMenuPopover<T: Selectable + IntoElement + 'static> {
    id: ElementId,
    align: PopoverAlign,
    anchor_override: Option<Anchor>,
    trigger: T,
    builder: MenuBuilder,
    on_open_change: Option<OpenChangeHandler>,
}

impl<T: Selectable + IntoElement + 'static> ChronoDropdownMenuPopover<T> {
    /// Registers a callback invoked when the dropdown opens or closes.
    pub fn on_open_change(
        mut self,
        callback: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }
}

impl<T: Selectable + IntoElement + 'static> RenderOnce for ChronoDropdownMenuPopover<T> {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let builder = self.builder;
        let menu_id: ElementId = (self.id.clone(), "menu-entity").into();
        let mut pop = Popover::new(self.id)
            .align(self.align)
            .bordered(false)
            .trigger(self.trigger)
            .content(move |_pop_state, window, cx| {
                let pop_weak = cx.entity().downgrade();
                let menu_slot = window.use_keyed_state(menu_id, cx, |window, cx| {
                    let menu =
                        PopupMenu::build(window, cx, |menu, window, cx| builder(menu, window, cx));
                    let focus = menu.read(cx).focus_handle(cx);
                    focus.focus(window, cx);
                    cx.subscribe(&menu, move |_, _, _: &DismissEvent, cx| {
                        let _ = pop_weak.update(cx, |_, cx| cx.emit(DismissEvent));
                    })
                    .detach();
                    menu
                });
                menu_slot.read(cx).clone()
            });

        if let Some(anchor) = self.anchor_override {
            pop = pop.anchor(anchor);
        }
        if let Some(cb) = self.on_open_change {
            pop = pop.on_open_change(move |open, window, cx| cb(open, window, cx));
        }
        pop
    }
}
