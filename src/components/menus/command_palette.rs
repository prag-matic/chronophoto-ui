//! Standalone and modal [`CommandPalette`] skinning `gpui_kit::component::command`
//! with `GridDropdownSurface`, `0px` chrome, and [`crate::components::shared::LayerPriority::MODAL`].

use std::rc::Rc;

use gpui_kit::base::StyledExt as _;
use gpui_kit::component::IndexPath;
use gpui_kit::component::command::Command;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use gpui_kit::component::command::{CommandEntry, CommandGroup, CommandItem, CommandState};

use crate::components::navigation::GridDropdownSurface;
use crate::components::overlays::{ModalBackdrop, ModalPlate};
use crate::components::shared::{CloseHandler, Kbd, resolve_mono_font};
use crate::theme::ChronoAppExt;

type ConfirmHandler = Rc<dyn Fn(IndexPath, &mut Window, &mut App)>;

/// Chronophoto-skinned command palette wrapping `gpui_kit::component::command::Command`
/// inside [`GridDropdownSurface`] (standalone) or [`ModalBackdrop`] + [`ModalPlate`] (`.modal(...)`).
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::prelude::*;
/// use chronophoto_ui::components::menus::{CommandItem, CommandPalette, CommandState};
///
/// # fn example(cx: &mut App, state: Entity<CommandState>) {
/// let palette = CommandPalette::new(&state)
///     .id("cmd-palette")
///     .placeholder("Filter commands...")
///     .item(CommandItem::new().label("Export Negative"));
/// let _ = palette;
/// # }
/// ```
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    style: StyleRefinement,
    state: Entity<CommandState>,
    entries: Vec<CommandEntry>,
    placeholder: SharedString,
    empty_label: SharedString,
    highlight_matches: bool,
    modal_open: Option<bool>,
    modal_width: Pixels,
    on_close: Option<CloseHandler>,
    on_confirm: Option<ConfirmHandler>,
}

impl CommandPalette {
    /// Creates a standalone [`CommandPalette`] bound to `state`.
    pub fn new(state: &Entity<CommandState>) -> Self {
        Self {
            id: ("command-palette", state.entity_id().as_u64()).into(),
            style: StyleRefinement::default(),
            state: state.clone(),
            entries: Vec::new(),
            placeholder: "Type a command...".into(),
            empty_label: "No matching commands".into(),
            highlight_matches: true,
            modal_open: None,
            modal_width: px(520.0),
            on_close: None,
            on_confirm: None,
        }
    }

    /// Creates a modal [`CommandPalette`] hosted in [`ModalBackdrop`] + [`ModalPlate`]
    /// at [`crate::components::shared::LayerPriority::MODAL`].
    pub fn modal(id: impl Into<ElementId>, state: &Entity<CommandState>, open: bool) -> Self {
        Self::new(state).id(id).modal_open(open)
    }

    /// Overrides the element ID.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the search input placeholder.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the empty-state message shown when no commands match.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty_label = label.into();
        self
    }

    /// Toggles modal hosting (`Some(open)`) vs standalone surface (`None`).
    pub fn modal_open(mut self, open: bool) -> Self {
        self.modal_open = Some(open);
        self
    }

    /// Sets the unscaled modal width when hosted in `.modal(...)` (defaults to `520px`).
    pub fn modal_width(mut self, width: Pixels) -> Self {
        self.modal_width = width;
        self
    }

    /// Adds an ungrouped [`CommandItem`].
    pub fn item(mut self, item: CommandItem) -> Self {
        self.entries.push(CommandEntry::Item(item));
        self
    }

    /// Adds a [`CommandGroup`].
    pub fn group(mut self, group: CommandGroup) -> Self {
        self.entries.push(CommandEntry::Group(group));
        self
    }

    /// Registers a close handler invoked on Escape or backdrop dismissal in modal mode.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when an item is confirmed.
    pub fn on_confirm(
        mut self,
        handler: impl Fn(IndexPath, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }
}

impl Styled for CommandPalette {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrono = cx.chrono();
        let palette = chrono.palette;
        let mono = resolve_mono_font(cx);
        let micro = chrono
            .typography
            .scale_token(chrono.tokens.typography.micro);
        let empty_text = self.empty_label;

        let mut cmd = Command::new(&self.state)
            .bordered(false)
            .highlight_matches(self.highlight_matches)
            .placeholder(self.placeholder)
            .footer(|_, _, _| {
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .when_some(Keystroke::parse("escape").ok(), |el, k| {
                        el.child(Kbd::new(k))
                    })
                    .when_some(Keystroke::parse("enter").ok(), |el, k| {
                        el.child(Kbd::new(k))
                    })
                    .into_any_element()
            })
            .empty(move |_, _, cx| {
                let c = cx.chrono();
                div()
                    .p(c.tokens.spacing.lg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(resolve_mono_font(cx))
                    .text_size(c.typography.scale_token(c.tokens.typography.micro))
                    .text_color(c.palette.chrome_muted.hsla())
                    .child(empty_text.clone())
                    .into_any_element()
            });

        for entry in self.entries {
            cmd = match entry {
                CommandEntry::Item(it) => cmd.item(it),
                CommandEntry::Group(gr) => cmd.group(gr),
                CommandEntry::Separator => cmd.separator(),
            };
        }
        if let Some(on_confirm) = self.on_confirm {
            cmd = cmd.on_confirm(move |idx, window, cx| on_confirm(idx, window, cx));
        }

        let inner = div()
            .id((self.id.clone(), "surface"))
            .w_full()
            .overflow_hidden()
            .font_family(mono)
            .text_size(micro)
            .bg(palette.popover_bg.hsla())
            .child(cmd.max_h(px(320.0)))
            .refine_style(&self.style)
            .test_support();

        if let Some(open) = self.modal_open {
            let plate = ModalPlate::new(self.modal_width)
                .id((self.id.clone(), "plate"))
                .p_0()
                .child(inner);
            return ModalBackdrop::new(self.id, plate)
                .open(open)
                .when_some(self.on_close, |m, cb| m.on_close(move |w, cx| cb(w, cx)))
                .into_any_element();
        }

        GridDropdownSurface::new((self.id.clone(), "dropdown-surface"))
            .w_full()
            .p_0()
            .child(inner)
            .into_any_element()
    }
}
