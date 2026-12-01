//! Construction-grid [`DataTable`] wrapping and re-exporting `gpui_kit::component::table`
//! with [`ControlSized`], [`FocusableExt`], and `0px` `.bordered(true)` / `.stripe(false)` defaults.

use gpui_kit::base::{FocusableExt, StyledExt as _};
use gpui_kit::component::Sizable as _;
use gpui_kit::component::Size as KitSize;
use gpui_kit::component::table::DataTable as BaseDataTable;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use gpui_kit::component::table::{
    Column, ColumnFixed, ColumnSort, TableDelegate, TableEvent, TableState,
};

use crate::components::shared::{ControlSize, ControlSized};

/// Construction-grid virtualized data table wrapping `gpui_kit::component::table::DataTable`
/// with `.bordered(true)` and `.stripe(false)` defaults.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::data::{DataTable, TableDelegate, TableState};
///
/// # fn example<D: TableDelegate>(cx: &mut App, state: Entity<TableState<D>>) {
/// let table = DataTable::new(&state)
///     .control_size(ControlSize::Sm)
///     .accessibility_label("Film Catalog");
/// let _ = table;
/// # }
/// ```
#[derive(IntoElement)]
pub struct DataTable<D: TableDelegate> {
    style: StyleRefinement,
    state: Entity<TableState<D>>,
    control_size: ControlSize,
    bordered: bool,
    stripe: bool,
    fixed_cols_border: bool,
    header_row_height: Option<Pixels>,
    scrollbar_visible: (bool, bool),
    focus_ring_enabled: bool,
    accessibility_label: Option<SharedString>,
}

impl<D: TableDelegate> DataTable<D> {
    /// Creates a new [`DataTable`] bound to `state` (`.bordered(true)`, `.stripe(false)`).
    pub fn new(state: &Entity<TableState<D>>) -> Self {
        Self {
            style: StyleRefinement::default(),
            state: state.clone(),
            control_size: ControlSize::Md,
            bordered: true,
            stripe: false,
            fixed_cols_border: true,
            header_row_height: None,
            scrollbar_visible: (true, true),
            focus_ring_enabled: true,
            accessibility_label: None,
        }
    }

    /// Toggles outer and row construction-grid borders (defaults to `true`).
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Toggles alternating row striping (defaults to `false`).
    pub fn stripe(mut self, stripe: bool) -> Self {
        self.stripe = stripe;
        self
    }

    /// Toggles inner borders on pinned left/right columns (defaults to `true`).
    pub fn fixed_cols_border(mut self, fixed: bool) -> Self {
        self.fixed_cols_border = fixed;
        self
    }

    /// Overrides the header row height.
    pub fn header_row_height(mut self, height: impl Into<Pixels>) -> Self {
        self.header_row_height = Some(height.into());
        self
    }

    /// Controls scrollbar visibility for vertical and horizontal axes.
    pub fn scrollbar_visible(mut self, vertical: bool, horizontal: bool) -> Self {
        self.scrollbar_visible = (vertical, horizontal);
        self
    }

    /// Sets the accessible table name (`aria_label`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl<D: TableDelegate> Styled for DataTable<D> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<D: TableDelegate> ControlSized for DataTable<D> {
    fn control_size(mut self, size: ControlSize) -> Self {
        self.control_size = size;
        self
    }
}

impl<D: TableDelegate> FocusableExt for DataTable<D> {
    fn focus_ring(mut self, enabled: bool) -> Self {
        self.focus_ring_enabled = enabled;
        self
    }

    fn is_focus_ring_enabled(&self) -> bool {
        self.focus_ring_enabled
    }
}

impl<D: TableDelegate> RenderOnce for DataTable<D> {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let kit_size = match self.control_size {
            ControlSize::Sm => KitSize::Small,
            ControlSize::Md => KitSize::Medium,
            ControlSize::Lg => KitSize::Large,
        };

        let table = BaseDataTable::new(&self.state)
            .with_size(kit_size)
            .bordered(self.bordered)
            .stripe(self.stripe)
            .fixed_cols_border(self.fixed_cols_border)
            .scrollbar_visible(self.scrollbar_visible.0, self.scrollbar_visible.1)
            .focus_ring(self.focus_ring_enabled)
            .when_some(self.header_row_height, |el, h| el.header_row_height(h))
            .when_some(self.accessibility_label, |el, l| el.accessibility_label(l));

        div().size_full().child(table).refine_style(&self.style)
    }
}
