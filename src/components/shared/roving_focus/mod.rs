//! Roving tabindex focus-group `Primitive` (`RovingFocusGroup`, `RovingAxis`, `RovingFocusItem`).

mod item;
mod nav;
mod scope;

pub use item::RovingFocusItem;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base::StyledExt as _;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, FocusHandle, InteractiveElement, Interactivity,
    IntoElement, KeyDownEvent, ParentElement, RenderOnce, SharedString, Stateful,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
};

use scope::RovingScope;

/// Callback invoked when [`RovingFocusGroup`] moves keyboard focus to a new child index.
pub type FocusChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Navigation axis for a [`RovingFocusGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RovingAxis {
    /// `Up`/`Down` move across items; `Left`/`Right` are ignored.
    #[default]
    Vertical,
    /// `Left`/`Right` move across items (mirrored in RTL); `Up`/`Down` are ignored.
    Horizontal,
    /// Two-dimensional grid with `columns` per row (`Left`/`Right` mirrored in RTL, `Up`/`Down` by column).
    Grid {
        /// Number of items per row (clamped to `>= 1`).
        columns: usize,
    },
}

pub(super) struct RovingEntry {
    pub(super) focus_state: Option<Entity<FocusHandle>>,
    pub(super) focus_handle: FocusHandle,
    pub(super) disabled: bool,
    pub(super) typeahead_label: Option<SharedString>,
    pub(super) rendered_tab_stop: bool,
}

#[derive(Default)]
pub(super) struct RovingGroupState {
    pub(super) entries: Vec<RovingEntry>,
    pub(super) last_focused_index: Option<usize>,
    pub(super) last_active_index: Option<usize>,
    pub(super) pending_active_index: Option<usize>,
    pub(super) tab_stop_index: Option<usize>,
    pub(super) typeahead_buffer: String,
    pub(super) typeahead_at: Option<Instant>,
}

pub(super) type RovingRegistry = Rc<RefCell<RovingGroupState>>;

/// Single-tab-stop roving focus container supporting `Vertical`, `Horizontal`, and `Grid`
/// arrow navigation, RTL mirroring, `Home`/`End`, wrapping, disabled skipping, and typeahead.
///
/// # Examples
///
/// ```rust,no_run
/// use chronophoto_ui::components::shared::{RovingAxis, RovingFocusGroup, RovingFocusItem};
/// use gpui_kit::ParentElement as _;
///
/// let _group = RovingFocusGroup::new("toolbar-group")
///     .axis(RovingAxis::Horizontal)
///     .wrap(true)
///     .child(RovingFocusItem::new("item-a"))
///     .child(RovingFocusItem::new("item-b"));
/// ```
#[derive(IntoElement)]
pub struct RovingFocusGroup {
    id: ElementId,
    base: Stateful<Div>,
    style: StyleRefinement,
    axis: RovingAxis,
    wrap: bool,
    typeahead: bool,
    active_index: Option<usize>,
    on_focus_change: Option<FocusChangeHandler>,
    children: Vec<AnyElement>,
}

impl RovingFocusGroup {
    /// Creates a new [`RovingFocusGroup`] with the given element `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            base: div().id(id.clone()),
            id,
            style: StyleRefinement::default(),
            axis: RovingAxis::Vertical,
            wrap: true,
            typeahead: false,
            active_index: None,
            on_focus_change: None,
            children: Vec::new(),
        }
    }

    /// Sets the navigation axis (`Vertical`, `Horizontal`, or `Grid { columns }`).
    pub fn axis(mut self, axis: RovingAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Controls whether arrow navigation wraps past the first/last enabled item (default `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Enables prefix-match typeahead focus jumps on printable character keys (default `false`).
    pub fn typeahead(mut self, enabled: bool) -> Self {
        self.typeahead = enabled;
        self
    }

    /// Hints the preferred active/selected item index for the group's single tab stop.
    pub fn active_index(mut self, index: Option<usize>) -> Self {
        self.active_index = index;
        self
    }

    /// Registers a callback fired with the newly focused item index on keyboard navigation.
    pub fn on_focus_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_focus_change = Some(Rc::new(handler));
        self
    }

    /// Registers an existing [`FocusHandle`] with the enclosing [`RovingFocusGroup`], returning
    /// `Some(tab_stop)` if a group scope is active during `request_layout`.
    pub fn register_item(
        focus_handle: &FocusHandle,
        disabled: bool,
        typeahead_label: Option<SharedString>,
    ) -> Option<bool> {
        push_roving_entry(None, focus_handle, disabled, typeahead_label)
    }

    /// Resolves or allocates a keyed [`FocusHandle`] and registers it with any enclosing
    /// [`RovingFocusGroup`], returning `(handle, Some(tab_stop))` inside a group.
    pub fn register_stateful_item(
        id: &ElementId,
        provided: Option<&FocusHandle>,
        disabled: bool,
        typeahead_label: Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> (FocusHandle, Option<bool>) {
        let (focus_state, focus_handle) = match provided {
            Some(handle) => (None, handle.clone()),
            None => {
                let entity = window
                    .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(false));
                let handle = entity.read(cx).clone();
                (Some(entity), handle)
            }
        };

        let tab_stop = push_roving_entry(focus_state, &focus_handle, disabled, typeahead_label);
        (focus_handle, tab_stop)
    }
}

fn push_roving_entry(
    focus_state: Option<Entity<FocusHandle>>,
    focus_handle: &FocusHandle,
    disabled: bool,
    typeahead_label: Option<SharedString>,
) -> Option<bool> {
    scope::with_current_registry(|registry| {
        let mut state = registry.borrow_mut();
        let stop = predict_tab_stop(&state, disabled);
        state.entries.push(RovingEntry {
            focus_state,
            focus_handle: focus_handle.clone(),
            disabled,
            typeahead_label,
            rendered_tab_stop: stop,
        });
        stop
    })
}

fn predict_tab_stop(state: &RovingGroupState, disabled: bool) -> bool {
    if disabled {
        return false;
    }
    let idx = state.entries.len();
    if let Some(stop) = state.tab_stop_index {
        return idx == stop;
    }
    if let Some(active) = state.pending_active_index {
        return idx == active;
    }
    !state.entries.iter().any(|entry| !entry.disabled)
}

impl Styled for RovingFocusGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for RovingFocusGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl InteractiveElement for RovingFocusGroup {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl StatefulInteractiveElement for RovingFocusGroup {}

impl RenderOnce for RovingFocusGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let registry = window
            .use_keyed_state(self.id, cx, |_, _| RovingRegistry::default())
            .read(cx)
            .clone();
        {
            let mut state = registry.borrow_mut();
            if state.last_active_index != self.active_index {
                let has_focus = state
                    .entries
                    .iter()
                    .any(|entry| entry.focus_handle.is_focused(window));
                state.last_active_index = self.active_index;
                if !has_focus {
                    state.last_focused_index = None;
                    state.tab_stop_index = None;
                }
            }
            state.pending_active_index = self.active_index;
        }

        let handler_registry = registry.clone();
        let config = nav::RovingConfig {
            axis: self.axis,
            wrap: self.wrap,
            typeahead: self.typeahead,
        };
        let on_focus_change = self.on_focus_change;

        let inner = self
            .base
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                nav::handle_key_down(
                    config,
                    &handler_registry,
                    on_focus_change.as_ref(),
                    ev,
                    window,
                    cx,
                );
            })
            .children(self.children)
            .refine_style(&self.style)
            .into_any_element();

        RovingScope { registry, inner }
    }
}
