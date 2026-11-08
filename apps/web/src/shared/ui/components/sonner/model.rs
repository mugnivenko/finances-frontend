use leptos::prelude::*;

use super::super::toast::{ToastType, ToastViewModel};
use super::SonnerPosition;

const VISIBLE_TOASTS: usize = 3;

#[derive(Clone, Copy)]
pub struct SonnerOptions {
    pub max_toasts: usize,
    pub single_mode: bool,
    pub position: SonnerPosition,
}

impl Default for SonnerOptions {
    fn default() -> Self {
        Self {
            max_toasts: 5,
            single_mode: false,
            position: SonnerPosition::default(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct SonnerViewModel {
    toasts: RwSignal<Vec<ToastViewModel>>,
    next_id: StoredValue<u64>,
    expanded: RwSignal<bool>,
    options: SonnerOptions,
}

impl SonnerViewModel {
    #[must_use]
    pub fn new(options: SonnerOptions) -> Self {
        Self {
            toasts: RwSignal::new(Vec::new()),
            next_id: StoredValue::new(0),
            expanded: RwSignal::new(false),
            options,
        }
    }

    #[must_use]
    pub fn position(self) -> SonnerPosition {
        self.options.position
    }

    #[must_use]
    pub fn top(self) -> bool {
        matches!(
            self.options.position,
            SonnerPosition::TopLeft | SonnerPosition::TopCenter | SonnerPosition::TopRight
        )
    }

    #[must_use]
    pub fn positive_only_swipe(self) -> bool {
        self.options.position == SonnerPosition::BottomRight
    }

    #[must_use]
    pub fn toasts(self) -> Vec<ToastViewModel> {
        self.toasts.get()
    }

    #[must_use]
    pub fn active(self) -> Vec<ToastViewModel> {
        self.toasts().into_iter().filter(|toast| !toast.removed()).collect()
    }

    pub fn show(self, variant: ToastType, title: impl Into<String>, description: impl Into<String>) -> ToastViewModel {
        let active: Vec<ToastViewModel> = self
            .toasts
            .get_untracked()
            .into_iter()
            .filter(|toast| !toast.removed_untracked())
            .collect();

        if self.options.single_mode {
            for toast in &active {
                toast.dismiss();
            }
        } else if active.len() >= self.options.max_toasts
            && let Some(oldest) = active.first()
        {
            oldest.dismiss();
        }

        let id = self.next_id.get_value();
        self.next_id.set_value(id + 1);
        let toast = ToastViewModel::new(id, variant, title.into(), description.into());
        self.toasts.update(|toasts| toasts.push(toast));
        toast
    }

    pub fn tick(self, elapsed_ms: u32) {
        let paused = self.expanded.get_untracked();
        let finished: Vec<u64> = self
            .toasts
            .get_untracked()
            .into_iter()
            .filter(|toast| toast.tick(elapsed_ms, paused))
            .map(ToastViewModel::id)
            .collect();

        if !finished.is_empty() {
            self.toasts.update(|toasts| toasts.retain(|toast| !finished.contains(&toast.id())));
        }
    }

    #[must_use]
    pub fn count(self) -> usize {
        self.active().len()
    }

    #[must_use]
    pub fn index(self, id: u64) -> usize {
        let active = self.active();
        active
            .iter()
            .position(|toast| toast.id() == id)
            .map_or(0, |position| active.len() - 1 - position)
    }

    #[must_use]
    pub fn visible(self, id: u64) -> bool {
        let index = self.index(id);
        index < VISIBLE_TOASTS && index < self.options.max_toasts
    }

    #[must_use]
    pub fn expanded(self) -> bool {
        self.expanded.get()
    }

    pub fn expand(self) {
        self.expanded.set(true);
    }

    pub fn collapse(self) {
        self.expanded.set(false);
    }
}

impl Default for SonnerViewModel {
    fn default() -> Self {
        Self::new(SonnerOptions::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    fn ids(toasts: Vec<ToastViewModel>) -> Vec<u64> {
        toasts.into_iter().map(ToastViewModel::id).collect()
    }

    #[test]
    fn show_beyond_max_dismisses_oldest() {
        let _owner = owner();
        let model = SonnerViewModel::new(SonnerOptions {
            max_toasts: 2,
            ..SonnerOptions::default()
        });
        model.show(ToastType::Info, "First", "");
        model.show(ToastType::Info, "Second", "");

        model.show(ToastType::Info, "Third", "");

        assert_eq!(ids(model.active()), vec![1, 2]);
    }

    #[test]
    fn single_mode_dismisses_previous_toasts() {
        let _owner = owner();
        let model = SonnerViewModel::new(SonnerOptions {
            single_mode: true,
            ..SonnerOptions::default()
        });
        model.show(ToastType::Info, "First", "");

        let latest = model.show(ToastType::Info, "Second", "");

        assert_eq!(ids(model.active()), vec![latest.id()]);
    }

    #[test]
    fn newest_toast_has_index_zero() {
        let _owner = owner();
        let model = SonnerViewModel::default();
        let older = model.show(ToastType::Info, "First", "");
        let newer = model.show(ToastType::Info, "Second", "");

        assert_eq!((model.index(newer.id()), model.index(older.id())), (0, 1));
    }

    #[test]
    fn only_three_newest_toasts_are_visible() {
        let _owner = owner();
        let model = SonnerViewModel::default();
        let oldest = model.show(ToastType::Info, "1", "");
        (0..3).for_each(|_| {
            model.show(ToastType::Info, "next", "");
        });

        assert!(!model.visible(oldest.id()));
    }

    #[test]
    fn tick_removes_finished_toasts() {
        let _owner = owner();
        let model = SonnerViewModel::default();
        let toast = model.show(ToastType::Info, "Hello", "");
        toast.dismiss();

        model.tick(300);

        assert!(model.toasts().is_empty());
    }

    #[test]
    fn expanded_pauses_toasts() {
        let _owner = owner();
        let model = SonnerViewModel::default();
        let toast = model.show(ToastType::Info, "Hello", "");
        model.expand();

        model.tick(5000);

        assert!(!toast.removed());
    }
}
