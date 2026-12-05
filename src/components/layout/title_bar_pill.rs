//! Floating `24px` [`TitleBarPill`] chrome chip and segmented tab container for [`super::WindowTitleBar`].

use gpui_kit::base::{LogicalStyledExt, StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::components::shared::{ClickHandler, resolve_mono_font};
use crate::theme::ChronoAppExt;

/// A single tab segment inside a [`TitleBarPill`].
pub struct TitleBarPillTab {
    label: SharedString,
    active: bool,
    on_click: Option<ClickHandler>,
}

impl TitleBarPillTab {
    /// Creates a new [`TitleBarPillTab`] with `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            active: false,
            on_click: None,
        }
    }

    /// Marks this segment as the currently selected tab.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Registers a click handler for selecting this tab.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(std::rc::Rc::new(handler));
        self
    }
}

/// Floating `24px` chrome pill for [`super::TitleBarVariant::Guttered`] titlebars.
///
/// Hosts inline brand/telemetry content, a flush [`crate::components::actions::GridCellButton`],
/// an interactive action chip, or segmented [`TitleBarPillTab`] items.
///
/// # Examples
///
/// ```
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::layout::{BrandPlate, TitleBarPill};
///
/// let pill = TitleBarPill::new("brand-pill")
///     .child(BrandPlate::new("CHRONO").bordered(false))
///     .child("v0.2");
/// let _ = pill;
/// ```
#[derive(IntoElement)]
pub struct TitleBarPill {
    id: ElementId,
    style: StyleRefinement,
    flush: bool,
    accent_hover: bool,
    on_click: Option<ClickHandler>,
    tabs: Vec<TitleBarPillTab>,
    children: Vec<AnyElement>,
}

impl TitleBarPill {
    /// Creates a new [`TitleBarPill`] with `chrome_elevated` fill and `chrome_border` perimeter.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            flush: false,
            accent_hover: false,
            on_click: None,
            tabs: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Removes internal padding and gap (for wrapping `GridCellButton` or flush controls).
    pub fn flush(mut self, flush: bool) -> Self {
        self.flush = flush;
        self
    }

    /// Highlights the clickable pill with `accent` / `accent_foreground` on hover.
    pub fn accent_hover(mut self, accent_hover: bool) -> Self {
        self.accent_hover = accent_hover;
        self
    }

    /// Registers a click handler on the pill (stops mouse-down propagation from titlebar drag).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(std::rc::Rc::new(handler));
        self
    }

    /// Appends a [`TitleBarPillTab`] segment to render this pill as a segmented tab switcher.
    pub fn tab(mut self, tab: TitleBarPillTab) -> Self {
        self.tabs.push(tab);
        self
    }
}

impl Styled for TitleBarPill {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TitleBarPill {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TitleBarPill {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let micro = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let height = chrono.typography.scale(px(24.0));
        let radius = chrono.tokens.radii.control;
        let chrome_border = palette.chrome_border.hsla();
        let chrome_elevated = palette.chrome_elevated.hsla();
        let chrome_hover = palette.chrome_hover.hsla();
        let chrome_text = palette.chrome_text.hsla();
        let chrome_muted = palette.chrome_muted.hsla();
        let accent = palette.accent.hsla();
        let accent_fg = palette.accent_foreground.hsla();

        let has_tabs = !self.tabs.is_empty();
        let is_flush = self.flush || has_tabs;
        let is_clickable = self.on_click.is_some();

        let tab_count = self.tabs.len();
        let id = self.id;
        let tab_elements = self
            .tabs
            .into_iter()
            .enumerate()
            .map(|(idx, tab)| {
                let is_last = idx + 1 == tab_count;
                let active = tab.active;
                let tab_id = (id.clone(), format!("tab-{idx}"));
                let mut seg = div()
                    .id(tab_id)
                    .h_full()
                    .px_2p5()
                    .when(!is_last, |el| {
                        el.border_e(px(1.0), cx).border_color(chrome_border)
                    })
                    .bg(if active {
                        chrome_elevated
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .when(!active, |el| {
                        el.hover(move |s| s.bg(chrome_hover).text_color(chrome_text))
                    })
                    .cursor_pointer()
                    .flex_row_dir(cx)
                    .items_center()
                    .font_family(mono.clone())
                    .text_size(micro)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if active { chrome_text } else { chrome_muted })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(tab.label);
                if let Some(handler) = tab.on_click {
                    seg = seg.on_click(move |ev, window, cx| handler(ev, window, cx));
                }
                seg
            })
            .collect::<Vec<_>>();

        div()
            .id(id)
            .h(height)
            .when(!is_flush, |el| el.px_2p5().gap_2())
            .rounded(radius)
            .border_1()
            .border_color(chrome_border)
            .bg(if has_tabs {
                gpui_kit::transparent_black()
            } else {
                chrome_elevated
            })
            .overflow_hidden()
            .flex_row_dir(cx)
            .items_center()
            .font_family(mono)
            .text_size(micro)
            .font_weight(if self.accent_hover {
                FontWeight::MEDIUM
            } else {
                FontWeight::SEMIBOLD
            })
            .text_color(if self.accent_hover {
                chrome_text
            } else {
                chrome_muted
            })
            .when(is_clickable, |el| {
                el.cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .when(self.accent_hover, |el| {
                        el.hover(move |s| s.bg(accent).text_color(accent_fg))
                    })
                    .when(!self.accent_hover, |el| {
                        el.hover(move |s| s.bg(chrome_hover).text_color(chrome_text))
                    })
            })
            .when_some(self.on_click, |el, handler| {
                el.on_click(move |ev, window, cx| handler(ev, window, cx))
            })
            .when(has_tabs, |el| el.children(tab_elements))
            .when(!has_tabs, |el| el.children(self.children))
            .refine_style(&self.style)
            .test_support()
    }
}
