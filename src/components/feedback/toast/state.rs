use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::{
    ToastManager, ToastMotion, ToastOptions, ToastStackState as BaseToastStackState,
    ToastTransitionStatus,
};
use gpui_kit::*;

use crate::components::shared::{AlertTone, ClickHandler};

/// Descriptor for a toast notification in [`super::ToastStack`].
///
/// # Examples
///
/// ```
/// use chronophoto_ui::components::feedback::ToastItem;
/// use chronophoto_ui::components::shared::AlertTone;
///
/// let item = ToastItem::new("saved", "SAVED").tone(AlertTone::Success);
/// assert!(item.effective_timeout().is_some());
/// ```
#[derive(Clone)]
pub struct ToastItem {
    /// Stable identifier (pushing with an existing ID replaces the toast).
    pub id: SharedString,
    /// Primary heading.
    pub title: SharedString,
    /// Optional secondary description.
    pub description: Option<SharedString>,
    /// Semantic [`AlertTone`] (`Danger`/`Warning` default to persistent; others auto-hide in `5s`).
    pub tone: AlertTone,
    /// Optional action button label.
    pub action_label: Option<SharedString>,
    /// Optional action click handler.
    pub on_action: Option<ClickHandler>,
    /// Explicit auto-hide duration override (`None` = persistent).
    pub timeout: Option<Option<Duration>>,
}

impl ToastItem {
    /// Creates a new [`ToastItem`] with `id` and `title` (`Info` tone, `5s` auto-hide).
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            tone: AlertTone::Info,
            action_label: None,
            on_action: None,
            timeout: None,
        }
    }

    /// Sets the secondary description text.
    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Sets the [`AlertTone`]. `Danger` and `Warning` are persistent by default.
    pub fn tone(mut self, tone: AlertTone) -> Self {
        self.tone = tone;
        self
    }

    /// Adds an action button to the toast card.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action_label = Some(label.into());
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Overrides auto-hide duration (`None` makes the toast persistent).
    pub fn timeout(mut self, timeout: Option<Duration>) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Resolves the effective timeout (`None` for `Danger`/`Warning`, `Some(5s)` otherwise).
    pub fn effective_timeout(&self) -> Option<Duration> {
        self.timeout.unwrap_or(match self.tone {
            AlertTone::Danger | AlertTone::Warning => None,
            AlertTone::Info | AlertTone::Success | AlertTone::Accent => {
                Some(Duration::from_secs(5))
            }
        })
    }
}

/// Entity state backing [`super::ToastStack`] and `ChronoRootPlugin`'s toast queue.
///
/// # Examples
///
/// ```no_run
/// use chronophoto_ui::components::feedback::ToastStackState;
/// use gpui_kit::{App, AppContext as _};
///
/// # fn example(cx: &mut App) {
/// let state = cx.new(ToastStackState::new);
/// let _ = state;
/// # }
/// ```
pub struct ToastStackState {
    pub(super) manager: ToastManager<SharedString, ToastItem>,
    pub(super) stack_state: BaseToastStackState,
    pub(super) focus_handle: FocusHandle,
    pub(super) max_visible: usize,
}

impl ToastStackState {
    /// Creates a new [`ToastStackState`] (`max_visible = 5`, `collapsed_visible = 3`).
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut motion = ToastMotion::sonner();
        if cx.reduce_motion() {
            motion.duration = Duration::ZERO;
            motion.exit_duration = Duration::ZERO;
        }
        Self {
            manager: ToastManager::new(motion),
            stack_state: BaseToastStackState::default(),
            focus_handle: cx.focus_handle(),
            max_visible: 5,
        }
    }

    /// Pushes or replaces a [`ToastItem`] in the queue.
    pub fn push_toast(&mut self, item: ToastItem, cx: &mut Context<Self>) {
        let id = item.id.clone();
        let timeout = item.effective_timeout();
        self.manager
            .push(id, item, ToastOptions { timeout }, Instant::now());
        cx.notify();
    }

    /// Begins exit transition for the toast with `id`.
    pub fn dismiss_toast(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let key: SharedString = id.to_owned().into();
        let changed = self.manager.dismiss(&key, Instant::now());
        if changed {
            cx.notify();
        }
        changed
    }

    /// Dismisses all active toasts.
    pub fn dismiss_all_toasts(&mut self, cx: &mut Context<Self>) {
        if !self.manager.dismiss_all(Instant::now()).is_empty() {
            cx.notify();
        }
    }

    /// Advances active toast timers (`50ms` tick); pauses when hovered or focused.
    pub fn advance(&mut self, cx: &mut Context<Self>) -> bool {
        let paused = self.stack_state.is_expanded();
        let res = self.manager.advance(Instant::now(), paused);
        if res.changed {
            cx.notify();
        }
        res.changed
    }

    /// Returns whether the stack has no mounted toasts.
    pub fn is_empty(&self) -> bool {
        self.manager.is_empty()
    }

    /// Returns the number of mounted toasts.
    pub fn len(&self) -> usize {
        self.manager.len()
    }

    /// Returns whether hover/focus currently expands the stack.
    pub fn is_expanded(&self) -> bool {
        self.stack_state.is_expanded()
    }

    pub(super) fn visible_items(
        &self,
    ) -> impl Iterator<Item = (&SharedString, &ToastItem, ToastTransitionStatus)> {
        self.manager.visible(self.max_visible)
    }
}
