//! Declarative [`AlertDialog`] composing `ModalBackdrop`, `ModalPlate`, and `GridModalFooter`
//! with `Role::AlertDialog`, `.close_on_backdrop_press(false)` default, and cancel-button `initial_focus`.

use std::rc::Rc;

use gpui_kit::base::StyledExt as _;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::{GridModalFooter, ModalBackdrop, ModalPlate};
use crate::components::actions::GridCellButton;
use crate::components::shared::{
    CellBorder, ClickHandler, CloseHandler, GridTone, resolve_mono_font, resolve_sans_font,
};
use crate::theme::ChronoAppExt;

/// Confirmation/alert modal dialog (`Role::AlertDialog`) with cancel-button default `initial_focus`
/// and `.close_on_backdrop_press(false)` default.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::overlays::AlertDialog;
///
/// let dlg = AlertDialog::new("delete-dlg")
///     .open(true)
///     .title("DELETE FRAME")
///     .description("This removes the negative permanently.")
///     .destructive(true)
///     .confirm_label("DELETE")
///     .cancel_label("CANCEL");
/// let _ = dlg;
/// ```
#[derive(IntoElement)]
pub struct AlertDialog {
    id: ElementId,
    style: StyleRefinement,
    open: bool,
    width: Pixels,
    title: Option<SharedString>,
    description: Option<SharedString>,
    cancel_label: SharedString,
    confirm_label: SharedString,
    destructive: bool,
    close_on_backdrop_press: bool,
    on_close: Option<CloseHandler>,
    on_cancel: Option<ClickHandler>,
    on_confirm: Option<ClickHandler>,
}

impl AlertDialog {
    /// Creates a new [`AlertDialog`] with the given `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: StyleRefinement::default(),
            open: false,
            width: px(420.0),
            title: None,
            description: None,
            cancel_label: "CANCEL".into(),
            confirm_label: "CONFIRM".into(),
            destructive: false,
            close_on_backdrop_press: false,
            on_close: None,
            on_cancel: None,
            on_confirm: None,
        }
    }

    /// Controls visibility.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the unscaled card width (defaults to `420px`).
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Sets the dialog title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the dialog description body text.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the cancel button label (defaults to `"CANCEL"`).
    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// Sets the confirm button label (defaults to `"CONFIRM"`).
    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = label.into();
        self
    }

    /// Uses danger accent styling for the confirm action.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Controls whether pressing the backdrop scrim dismisses the dialog (defaults to `false`).
    pub fn close_on_backdrop_press(mut self, close: bool) -> Self {
        self.close_on_backdrop_press = close;
        self
    }

    /// Registers a close handler invoked on Escape, Cancel, or Confirm.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when Cancel is clicked.
    pub fn on_cancel(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when Confirm is clicked.
    pub fn on_confirm(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }
}

impl Styled for AlertDialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cancel_focus = window
            .use_keyed_state((self.id.clone(), "cancel-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();

        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let sans = resolve_sans_font(cx);
        let heading_size = chrono
            .typography
            .scale_token(chrono.tokens.typography.heading);
        let body_size = chrono.typography.scale_token(chrono.tokens.typography.body);

        let on_close_cancel = self.on_close.clone();
        let on_cancel = self.on_cancel;
        let cancel_btn = GridCellButton::new((self.id.clone(), "cancel"))
            .label(self.cancel_label)
            .tone(GridTone::Surface)
            .border(CellBorder::Start)
            .track_focus(&cancel_focus)
            .on_click(move |ev, window, cx| {
                if let Some(ref f) = on_cancel {
                    f(ev, window, cx);
                }
                if let Some(ref c) = on_close_cancel {
                    c(window, cx);
                }
            });

        let on_close_confirm = self.on_close.clone();
        let on_confirm = self.on_confirm;
        let confirm_btn = GridCellButton::new((self.id.clone(), "confirm"))
            .label(self.confirm_label)
            .tone(GridTone::Primary)
            .border(CellBorder::Start)
            .when(self.destructive, |el| {
                el.rest_bg(palette.danger.hsla())
                    .rest_fg(palette.danger_foreground.hsla())
                    .hover_bg(palette.danger.hsla())
            })
            .on_click(move |ev, window, cx| {
                if let Some(ref f) = on_confirm {
                    f(ev, window, cx);
                }
                if let Some(ref c) = on_close_confirm {
                    c(window, cx);
                }
            });

        let plate = ModalPlate::new(self.width)
            .id((self.id.clone(), "plate"))
            .when_some(self.title, |p, title| {
                p.child(
                    div()
                        .font_family(mono)
                        .text_size(heading_size)
                        .text_color(palette.chrome_text.hsla())
                        .child(title),
                )
            })
            .when_some(self.description, |p, desc| {
                p.child(
                    div()
                        .font_family(sans)
                        .text_size(body_size)
                        .text_color(palette.chrome_muted.hsla())
                        .child(desc),
                )
            })
            .footer(GridModalFooter::new().child(cancel_btn).child(confirm_btn))
            .refine_style(&self.style);

        ModalBackdrop::new(self.id, plate)
            .open(self.open)
            .role(Role::AlertDialog)
            .close_on_backdrop_press(self.close_on_backdrop_press)
            .initial_focus(&cancel_focus)
            .when_some(self.on_close, |m, cb| m.on_close(move |w, cx| cb(w, cx)))
    }
}
