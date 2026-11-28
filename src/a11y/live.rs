//! Declarative [`LiveRegion`] primitive and global [`Announcer`] coordinator.

use gpui_kit::accesskit::Live;
use gpui_kit::base::{StyledExt as _, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, Global, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, div, px,
};

use super::A11yExt;

/// Declarative ARIA live-region primitive emitting `Role::Status` (`Live::Polite`)
/// or `Role::Alert` (`Live::Assertive`).
///
/// # Examples
///
/// ```
/// use chronophoto_ui::a11y::{Live, LiveRegion};
///
/// let polite = LiveRegion::polite("export-status").label("Export complete");
/// let assertive = LiveRegion::assertive("auth-error").label("Token expired");
/// let _ = (polite, assertive, Live::Polite);
/// ```
#[derive(IntoElement)]
pub struct LiveRegion {
    id: ElementId,
    live: Live,
    label: Option<SharedString>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl LiveRegion {
    /// Creates a [`LiveRegion`] with the given `id` and AccessKit `live` politeness.
    pub fn new(id: impl Into<ElementId>, live: Live) -> Self {
        Self {
            id: id.into(),
            live,
            label: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Creates a polite (`Role::Status`, `Live::Polite`) live region.
    pub fn polite(id: impl Into<ElementId>) -> Self {
        Self::new(id, Live::Polite)
    }

    /// Creates an assertive (`Role::Alert`, `Live::Assertive`) live region.
    pub fn assertive(id: impl Into<ElementId>) -> Self {
        Self::new(id, Live::Assertive)
    }

    /// Overrides the live-region politeness (`Live::Polite`, `Live::Assertive`, or `Live::Off`).
    pub fn live(mut self, live: Live) -> Self {
        self.live = live;
        self
    }

    /// Sets an accessible label announced for this live region.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Alias for [`Self::label`].
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        self.label(label)
    }
}

impl Styled for LiveRegion {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for LiveRegion {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LiveRegion {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let role = match self.live {
            Live::Assertive => Role::Alert,
            Live::Polite | Live::Off => Role::Status,
        };
        div()
            .id(self.id)
            .role(role)
            .when_some(self.label, |el, label| el.aria_label(label))
            .refine_style(&self.style)
            .a11y_live(self.live)
            .test_support()
            .children(self.children)
    }
}

/// Single announcement payload paired with a monotonic sequence token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    /// Text announced to assistive technology.
    pub message: SharedString,
    /// Monotonically increasing sequence number so repeated identical messages re-trigger.
    pub seq: u64,
}

/// Global screen-reader announcement coordinator backed by polite and assertive live regions.
///
/// Initialized automatically by [`crate::init`]. Calling [`Announcer::polite`] or
/// [`Announcer::assertive`] before initialization is a safe no-op.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::a11y::Announcer;
/// use chronophoto_ui::gpui_kit::App;
///
/// # fn notify(cx: &mut App) {
/// chronophoto_ui::init(cx);
/// Announcer::polite("Saved 12 frames", cx);
/// Announcer::assertive("Disk full", cx);
/// # }
/// ```
#[derive(Debug, Clone, Default)]
pub struct Announcer {
    next_seq: u64,
    polite: Option<Announcement>,
    assertive: Option<Announcement>,
}

impl Global for Announcer {}

impl Announcer {
    /// Ensures the [`Announcer`] global is registered on `cx`.
    pub fn ensure_initialized(cx: &mut App) {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }
    }

    /// Queues a polite (`Live::Polite`) announcement without stealing focus.
    ///
    /// No-ops safely when [`Announcer`] has not been initialized.
    pub fn polite(message: impl Into<SharedString>, cx: &mut App) {
        Self::announce(message.into(), Live::Polite, cx);
    }

    /// Queues an assertive (`Live::Assertive`) announcement without stealing focus.
    ///
    /// No-ops safely when [`Announcer`] has not been initialized.
    pub fn assertive(message: impl Into<SharedString>, cx: &mut App) {
        Self::announce(message.into(), Live::Assertive, cx);
    }

    /// Returns the most recent polite announcement, if any.
    pub fn polite_announcement(cx: &App) -> Option<&Announcement> {
        cx.try_global::<Self>().and_then(|a| a.polite.as_ref())
    }

    /// Returns the most recent assertive announcement, if any.
    pub fn assertive_announcement(cx: &App) -> Option<&Announcement> {
        cx.try_global::<Self>().and_then(|a| a.assertive.as_ref())
    }

    fn announce(message: SharedString, live: Live, cx: &mut App) {
        if cx.try_global::<Self>().is_none() {
            return;
        }
        let state = cx.global_mut::<Self>();
        state.next_seq = state.next_seq.saturating_add(1);
        let payload = Announcement {
            message,
            seq: state.next_seq,
        };
        match live {
            Live::Assertive => state.assertive = Some(payload),
            Live::Polite | Live::Off => state.polite = Some(payload),
        }
    }
}

fn hidden_1px<E: Styled>(el: E) -> E {
    el.absolute()
        .top_0()
        .left_0()
        .w(px(1.0))
        .h(px(1.0))
        .overflow_hidden()
}

/// Visually hidden `1px × 1px` host rendering polite and assertive [`Announcer`] live regions.
///
/// Mounted automatically by [`crate::ChronoRootPlugin`] in `gpui_kit::open_window` roots,
/// or explicitly by applications using custom window roots.
#[derive(IntoElement, Default)]
pub struct AnnouncerHost;

impl AnnouncerHost {
    /// Creates a new [`AnnouncerHost`].
    pub const fn new() -> Self {
        Self
    }

    fn render_slot(live: Live, payload: Option<Announcement>) -> LiveRegion {
        let (id, seq_prefix) = match live {
            Live::Assertive => (
                "chrono-announcer-assertive",
                "chrono-announcer-assertive-seq",
            ),
            Live::Polite | Live::Off => ("chrono-announcer-polite", "chrono-announcer-polite-seq"),
        };
        let region = hidden_1px(LiveRegion::new(id, live)).opacity(0.0);
        match payload {
            Some(ann) => region
                .label(ann.message.clone())
                .child(div().id((seq_prefix, ann.seq)).child(ann.message)),
            None => region,
        }
    }
}

impl RenderOnce for AnnouncerHost {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let polite = Announcer::polite_announcement(cx).cloned();
        let assertive = Announcer::assertive_announcement(cx).cloned();

        hidden_1px(div().id("chrono-announcer-host"))
            .child(Self::render_slot(Live::Polite, polite))
            .child(Self::render_slot(Live::Assertive, assertive))
    }
}
