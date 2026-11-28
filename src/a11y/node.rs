//! Zero-layout-cost AccessKit wrapper (`A11yNode`) and fluent extension trait (`A11yExt`).

use gpui_kit::accesskit::{self, Live};
use gpui_kit::{
    A11ySubtreeBuilder, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    InteractiveElement, Interactivity, IntoElement, LayoutId, ParentElement, Pixels, Role,
    StyleRefinement, Styled, Window,
};

/// Zero-layout-cost accessibility wrapper around an element `E` that augments its
/// `accesskit::Node` with `disabled`, `live`, and `modal` state.
///
/// Apply `.a11y_*()` before `.test_support()` and `.track_focus()` so `gpui_kit::base::TestSupportExt`
/// snapshots capture all emitted AccessKit flags.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::a11y::{A11yExt, Live};
/// use chronophoto_ui::gpui_kit::{
///     Element, InteractiveElement, Role, StatefulInteractiveElement, accesskit, div,
/// };
///
/// let el = div()
///     .id("cell-action")
///     .role(Role::Button)
///     .a11y_disabled(true)
///     .a11y_live(Live::Polite)
///     .a11y_modal(true);
///
/// let mut node = accesskit::Node::new(el.a11y_role().unwrap());
/// el.write_a11y_info(&mut node);
/// assert!(node.is_disabled());
/// assert_eq!(node.live(), Some(Live::Polite));
/// assert!(node.is_modal());
/// ```
pub struct A11yNode<E> {
    inner: E,
    disabled: bool,
    live: Option<Live>,
    modal: bool,
}

impl<E> A11yNode<E> {
    /// Wraps `inner` with default AccessKit augmentation flags (`false` / `None`).
    pub fn new(inner: E) -> Self {
        Self {
            inner,
            disabled: false,
            live: None,
            modal: false,
        }
    }

    /// Marks the emitted `accesskit::Node` as disabled when `disabled` is `true`.
    pub fn a11y_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `accesskit::Node::set_live(live)` on the emitted accessibility node.
    pub fn a11y_live(mut self, live: Live) -> Self {
        self.live = Some(live);
        self
    }

    /// Marks the emitted `accesskit::Node` as modal when `modal` is `true`.
    pub fn a11y_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }
}

/// Extension trait for attaching `disabled`, `live`, and `modal` AccessKit semantics
/// directly to raw GPUI interactive elements such as `div().id(...)`.
pub trait A11yExt: Element + InteractiveElement + Sized {
    /// Marks this element's AccessKit node as disabled while `disabled` is `true`.
    fn a11y_disabled(self, disabled: bool) -> A11yNode<Self> {
        A11yNode::new(self).a11y_disabled(disabled)
    }

    /// Sets the AccessKit live-region politeness on this element's node.
    fn a11y_live(self, live: Live) -> A11yNode<Self> {
        A11yNode::new(self).a11y_live(live)
    }

    /// Marks this element's AccessKit node as modal when `modal` is `true`.
    fn a11y_modal(self, modal: bool) -> A11yNode<Self> {
        A11yNode::new(self).a11y_modal(modal)
    }
}

impl<E: Element + InteractiveElement> A11yExt for E {}

impl<E: Element> IntoElement for A11yNode<E> {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl<E: InteractiveElement> InteractiveElement for A11yNode<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl<E: Styled> Styled for A11yNode<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl<E: ParentElement> ParentElement for A11yNode<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui_kit::AnyElement>) {
        self.inner.extend(elements);
    }
}

impl<E: Element> Element for A11yNode<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.inner.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.inner
            .prepaint(id, inspector, bounds, layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner
            .paint(id, inspector, bounds, layout, prepaint, window, cx)
    }

    fn a11y_role(&self) -> Option<Role> {
        self.inner.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.inner.write_a11y_info(node);
        if self.disabled {
            node.set_disabled();
        }
        if let Some(live) = self.live {
            node.set_live(live);
        }
        if self.modal {
            node.set_modal();
        }
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        self.inner.a11y_synthetic_children(prepaint, builder);
    }
}
