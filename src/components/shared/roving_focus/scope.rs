use std::cell::RefCell;

use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window,
};

use super::{RovingRegistry, nav};

thread_local! {
    static ROVING_STACK: RefCell<Vec<RovingRegistry>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn with_current_registry<R>(f: impl FnOnce(&RovingRegistry) -> R) -> Option<R> {
    ROVING_STACK.with(|stack| {
        let registry = stack.borrow().last().cloned()?;
        Some(f(&registry))
    })
}

pub(super) struct RovingScope {
    pub(super) registry: RovingRegistry,
    pub(super) inner: AnyElement,
}

impl IntoElement for RovingScope {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for RovingScope {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.registry.borrow_mut().entries.clear();
        ROVING_STACK.with(|stack| stack.borrow_mut().push(self.registry.clone()));
        let layout_id = self.inner.request_layout(window, cx);
        ROVING_STACK.with(|stack| stack.borrow_mut().pop());
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        nav::sync_tab_stops(&self.registry, window, cx);
        self.inner.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.paint(window, cx);
    }
}
