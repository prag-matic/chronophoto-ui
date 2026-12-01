//! Behavioral, AccessKit (`ElementSnapshot` + `write_a11y_info`), keyboard/RTL,
//! `ThemeSync` `table*`, and `200%` scaling tests for Ticket 12 virtualized data primitives.

use std::sync::{Arc, Mutex};

use gpui_kit::base::{LayoutDirection, Root, test_support};
use gpui_kit::component::Theme;
use gpui_kit::{
    App, AppContext as _, Context, ElementId, Entity, IntoElement, Modifiers, MouseButton,
    ParentElement as _, Render, Role, Styled as _, TestAppContext, VisualTestContext, Window,
    WindowAppearance, div, px,
};

use super::data::{
    Column, DataTable, TableDelegate, TableState, Tree, TreeItem, TreeState, VirtualList,
    VirtualListState,
};
use super::shared::ControlSized;
use crate::palette::CHRONOPHOTOGRAPHIC;
use crate::theme::{ChronoTheme, ThemeTypography, apply_theme};

struct TestDelegate {
    cols: Vec<Column>,
    rows: Vec<(&'static str, &'static str)>,
}

impl TestDelegate {
    fn new() -> Self {
        Self {
            cols: vec![Column::new("name", "STOCK"), Column::new("iso", "ISO")],
            rows: vec![("Portra 400", "400"), ("Velvia 50", "50")],
        }
    }
}

impl TableDelegate for TestDelegate {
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
        let val = if col_ix == 0 {
            self.rows[row_ix].0
        } else {
            self.rows[row_ix].1
        };
        div().child(val)
    }
}

struct DataHarness {
    list_state: Entity<VirtualListState>,
    empty_list_state: Entity<VirtualListState>,
    table_state: Entity<TableState<TestDelegate>>,
    tree_state: Entity<TreeState>,
    empty_tree_state: Entity<TreeState>,
    last_selected: Arc<Mutex<Option<usize>>>,
    last_ctx_row: Arc<Mutex<Option<usize>>>,
}

impl Render for DataHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let sel_cb = self.last_selected.clone();
        let ctx_cb = self.last_ctx_row.clone();

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div().h(px(120.0)).child(
                    VirtualList::new(&self.list_state)
                        .id("vl-main")
                        .sm()
                        .selectable(true)
                        .on_select(move |ix, _, _| *sel_cb.lock().unwrap() = Some(ix))
                        .render_item(|ix, _, _, _, _| {
                            div().child(format!("Item {ix}")).into_any_element()
                        }),
                ),
            )
            .child(
                div().h(px(80.0)).child(
                    VirtualList::new(&self.empty_list_state)
                        .id("vl-empty")
                        .empty_title("EMPTY LIST"),
                ),
            )
            .child(
                div().h(px(140.0)).child(
                    DataTable::new(&self.table_state)
                        .sm()
                        .accessibility_label("Stocks"),
                ),
            )
            .child(
                div().h(px(120.0)).child(
                    Tree::new(&self.tree_state)
                        .id("tr-main")
                        .sm()
                        .indent_guides(true)
                        .on_context_menu(move |ix, _, _, _, _| *ctx_cb.lock().unwrap() = Some(ix)),
                ),
            )
            .child(
                div().h(px(80.0)).child(
                    Tree::new(&self.empty_tree_state)
                        .id("tr-empty")
                        .empty_title("EMPTY TREE"),
                ),
            )
    }
}

fn setup(cx: &mut TestAppContext) -> (&mut VisualTestContext, Entity<DataHarness>) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
        apply_theme("chronophotographic", WindowAppearance::Dark, false, cx);
    });
    let mut handle = None;
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let list_state = cx.new(|cx| VirtualListState::new(25, cx));
        let empty_list_state = cx.new(|cx| VirtualListState::new(0, cx));
        let table_state = cx.new(|cx| TableState::new(TestDelegate::new(), window, cx));
        let tree_state = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("roll-1", "Roll 01")
                    .expanded(true)
                    .child(TreeItem::new("f1", "Frame 01")),
            ])
        });
        let empty_tree_state = cx.new(|cx| TreeState::new(cx));
        let view = cx.new(|_| DataHarness {
            list_state,
            empty_list_state,
            table_state,
            tree_state,
            empty_tree_state,
            last_selected: Arc::default(),
            last_ctx_row: Arc::default(),
        });
        handle = Some(view.clone());
        Root::new(view, window, cx)
    });
    vcx.update(|window, cx| {
        window.activate_window();
        window.draw(cx).clear(cx);
    });
    (vcx, handle.unwrap())
}

#[gpui_kit::test]
fn virtual_list_selection_keyboard_empty_and_200_scaling(cx: &mut TestAppContext) {
    let (vcx, view) = setup(cx);
    let item1_center = vcx.update(|window, cx| {
        let vl = test_support::find(window, &[], &"vl-main".into()).unwrap();
        assert_eq!(vl.role(), Some(Role::ListBox));
        assert!(
            test_support::find(window, &[], &(ElementId::from("vl-empty"), "empty").into())
                .is_some()
        );
        let item0 = test_support::find(window, &[], &(ElementId::from("vl-main"), "item-0").into())
            .unwrap();
        assert_eq!(item0.role(), Some(Role::ListItem));
        assert_eq!(item0.bounds().size.height, px(24.0));
        let item1 = test_support::find(window, &[], &(ElementId::from("vl-main"), "item-1").into())
            .unwrap();
        view.read(cx).list_state.read(cx).scroll_handle().bounds();
        item1.bounds().center()
    });

    vcx.simulate_click(item1_center, Modifiers::default());
    vcx.update(|_, cx| {
        assert_eq!(view.read(cx).list_state.read(cx).selected(), Some(1));
        assert_eq!(*view.read(cx).last_selected.lock().unwrap(), Some(1));
    });

    vcx.simulate_keystrokes("down enter");
    vcx.update(|_, cx| {
        assert_eq!(view.read(cx).list_state.read(cx).selected(), Some(2));
        assert_eq!(*view.read(cx).last_selected.lock().unwrap(), Some(2));
    });

    vcx.update(|window, cx| {
        ChronoTheme::apply(
            CHRONOPHOTOGRAPHIC,
            ThemeTypography::default().with_ui_scale(2.0),
            cx,
        );
        window.draw(cx).clear(cx);
        let item0 = test_support::find(window, &[], &(ElementId::from("vl-main"), "item-0").into())
            .unwrap();
        assert_eq!(item0.bounds().size.height, px(48.0));
        let row0 =
            test_support::find(window, &[], &(ElementId::from("tr-main"), "row-0").into()).unwrap();
        assert_eq!(row0.bounds().size.height, px(48.0));
    });
}

#[gpui_kit::test]
fn data_table_theme_sync_and_tree_rtl_context_menu(cx: &mut TestAppContext) {
    let (vcx, view) = setup(cx);
    vcx.update(|window, cx| {
        let theme = cx.global::<Theme>();
        assert_eq!(theme.table, CHRONOPHOTOGRAPHIC.surface_bg.hsla());
        assert_eq!(
            theme.table_head,
            CHRONOPHOTOGRAPHIC.surface_header_bg.hsla()
        );
        assert_eq!(
            theme.table_active,
            CHRONOPHOTOGRAPHIC.surface_selected.hsla()
        );
        assert_eq!(theme.table_active_border, CHRONOPHOTOGRAPHIC.accent.hsla());
        assert_eq!(
            theme.table_row_border,
            CHRONOPHOTOGRAPHIC.surface_border.hsla()
        );

        assert!(
            test_support::find(window, &[], &(ElementId::from("tr-empty"), "empty").into())
                .is_some()
        );
        LayoutDirection::Rtl.set_global(cx);
        window.draw(cx).clear(cx);
        let row0 =
            test_support::find(window, &[], &(ElementId::from("tr-main"), "row-0").into()).unwrap();
        assert_eq!(row0.bounds().size.height, px(24.0));
        LayoutDirection::Ltr.set_global(cx);
    });
    let pt = vcx.update(|window, _| {
        test_support::find(window, &[], &(ElementId::from("tr-main"), "row-0").into())
            .unwrap()
            .bounds()
            .center()
    });
    vcx.simulate_mouse_down(pt, MouseButton::Right, Modifiers::default());
    vcx.update(|_, cx| {
        assert_eq!(*view.read(cx).last_ctx_row.lock().unwrap(), Some(0));
    });
}
