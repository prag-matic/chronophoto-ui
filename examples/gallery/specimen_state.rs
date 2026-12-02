//! Interactive state entities and delegates for all gallery specimen sections.

use chronophoto_ui::components::data::{
    Column, TableDelegate, TableState, TreeItem, TreeState, VirtualListState,
};
use chronophoto_ui::components::forms::{
    CalendarDate, CalendarSelection, ComboboxState, SelectState, SliderState, TextareaState,
    TimeValue,
};
use gpui_kit::component::input::InputState;
use gpui_kit::*;

pub(crate) struct GalleryTableDelegate {
    cols: Vec<Column>,
    rows: Vec<(&'static str, &'static str, &'static str)>,
}

impl GalleryTableDelegate {
    pub(crate) fn new() -> Self {
        Self {
            cols: vec![
                Column::new("roll", "ROLL").width(px(100.0)),
                Column::new("stock", "STOCK").width(px(320.0)),
                Column::new("iso", "ISO").width(px(140.0)),
            ],
            rows: vec![
                ("042", "Portra 400", "400"),
                ("043", "Ilford HP5", "400"),
                ("044", "Velvia 50", "50"),
            ],
        }
    }
}

impl TableDelegate for GalleryTableDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.cols.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.cols[col_ix].clone()
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let row = self.rows[row_ix];
        let val = match col_ix {
            0 => row.0,
            1 => row.1,
            _ => row.2,
        };
        div().child(val)
    }
}

pub(crate) struct GallerySpecimenState {
    pub(crate) checkbox_checked: bool,
    pub(crate) switch_checked: bool,
    pub(crate) radio_value: &'static str,
    pub(crate) slider_state: Entity<SliderState>,
    pub(crate) num_state: Entity<InputState>,
    pub(crate) ta_state: Entity<TextareaState>,
    pub(crate) select_state: Entity<SelectState<&'static str>>,
    pub(crate) combo_state: Entity<ComboboxState<&'static str>>,
    pub(crate) acc_expanded: Vec<&'static str>,
    pub(crate) collapsible_open: bool,
    pub(crate) alert_open: bool,
    pub(crate) sheet_open: bool,
    pub(crate) toast_seq: usize,
    pub(crate) vlist_state: Entity<VirtualListState>,
    pub(crate) table_state: Entity<TableState<GalleryTableDelegate>>,
    pub(crate) tree_state: Entity<TreeState>,
    pub(crate) toggle_pressed: bool,
    pub(crate) segmented_idx: usize,
    pub(crate) tags: Vec<(&'static str, bool)>,
    pub(crate) calendar_val: CalendarSelection,
    pub(crate) date_picker_val: CalendarSelection,
    pub(crate) time_val: TimeValue,
    pub(crate) card_selected: bool,
}

impl GallerySpecimenState {
    pub(crate) fn new(window: &mut Window, cx: &mut App) -> Self {
        let slider_state = cx.new(|_| SliderState::new().min(-2.0).max(2.0).default_value(0.5));
        let num_state = cx.new(|cx| InputState::new(window, cx).default_value("400"));
        let ta_state = cx.new(|cx| TextareaState::new(window, cx).placeholder("Roll notes..."));
        let select_state = cx.new(|cx| {
            let mut st = SelectState::new(cx);
            st.set_selected(Some("portra"), cx);
            st
        });
        let combo_state = cx.new(|cx| ComboboxState::new(window, cx));
        let vlist_state = cx.new(|cx| VirtualListState::new(50, cx));
        let table_state = cx.new(|cx| TableState::new(GalleryTableDelegate::new(), window, cx));
        let tree_state = cx.new(|cx| {
            let mut st = TreeState::new(cx);
            st.set_items(
                vec![
                    TreeItem::new("2026", "2026 Negatives")
                        .expanded(true)
                        .child(TreeItem::new("roll-42", "Roll 042 · Portra 400"))
                        .child(TreeItem::new("roll-43", "Roll 043 · HP5 Plus")),
                    TreeItem::new("2025", "2025 Archive")
                        .child(TreeItem::new("roll-12", "Roll 012 · Velvia 50")),
                ],
                cx,
            );
            st
        });

        Self {
            checkbox_checked: true,
            switch_checked: false,
            radio_value: "dng",
            slider_state,
            num_state,
            ta_state,
            select_state,
            combo_state,
            acc_expanded: vec!["exp"],
            collapsible_open: true,
            alert_open: false,
            sheet_open: false,
            toast_seq: 0,
            vlist_state,
            table_state,
            tree_state,
            toggle_pressed: true,
            segmented_idx: 0,
            tags: vec![("RAW", true), ("35mm", false), ("Portra 400", false)],
            calendar_val: CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 2))),
            date_picker_val: CalendarSelection::Single(Some(CalendarDate::new(2026, 12, 10))),
            time_val: TimeValue::hms_ms(14, 30, 5, 120),
            card_selected: true,
        }
    }

    pub(crate) fn observe<V: 'static>(&self, cx: &mut Context<V>) {
        cx.observe(&self.select_state, |_, _, cx| cx.notify())
            .detach();
        cx.observe(&self.combo_state, |_, _, cx| cx.notify())
            .detach();
        let search = self.combo_state.read(cx).search().clone();
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
    }
}
