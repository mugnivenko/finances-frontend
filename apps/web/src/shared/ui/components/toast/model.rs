use leptos::prelude::*;

const DISMISS_DELAY_MS: u32 = 5000;
const EXIT_DURATION_MS: u32 = 300;
const SWIPE_THRESHOLD: f64 = 45.0;
const SWIPE_VELOCITY_THRESHOLD: f64 = 0.11;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, strum::Display)]
pub enum ToastType {
    #[default]
    Default,
    Success,
    Error,
    Warning,
    Info,
    Loading,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwipeAxis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swipe {
    pub origin: Option<(f64, f64)>,
    pub started_at: f64,
    pub axis: Option<SwipeAxis>,
    pub amount_x: f64,
    pub amount_y: f64,
}

#[derive(Clone, Copy)]
pub struct ToastViewModel {
    id: u64,
    variant: RwSignal<ToastType>,
    title: RwSignal<String>,
    description: RwSignal<String>,
    removed: RwSignal<bool>,
    mounted: RwSignal<bool>,
    remaining_ms: RwSignal<u32>,
    exit_ms: RwSignal<u32>,
    swipe: RwSignal<Swipe>,
}

impl ToastViewModel {
    #[must_use]
    pub fn new(id: u64, variant: ToastType, title: String, description: String) -> Self {
        Self {
            id,
            variant: RwSignal::new(variant),
            title: RwSignal::new(title),
            description: RwSignal::new(description),
            removed: RwSignal::new(false),
            mounted: RwSignal::new(false),
            remaining_ms: RwSignal::new(DISMISS_DELAY_MS),
            exit_ms: RwSignal::new(EXIT_DURATION_MS),
            swipe: RwSignal::new(Swipe::default()),
        }
    }

    #[must_use]
    pub fn id(self) -> u64 {
        self.id
    }

    #[must_use]
    pub fn variant(self) -> ToastType {
        self.variant.get()
    }

    #[must_use]
    pub fn title(self) -> String {
        self.title.get()
    }

    #[must_use]
    pub fn description(self) -> String {
        self.description.get()
    }

    #[must_use]
    pub fn removed(self) -> bool {
        self.removed.get()
    }

    #[must_use]
    pub fn removed_untracked(self) -> bool {
        self.removed.get_untracked()
    }

    #[must_use]
    pub fn mounted(self) -> bool {
        self.mounted.get()
    }

    #[must_use]
    pub fn offscreen(self) -> bool {
        !self.mounted() || self.removed()
    }

    #[must_use]
    pub fn swipe(self) -> Swipe {
        self.swipe.get()
    }

    #[must_use]
    pub fn swiping(self) -> bool {
        self.swipe.with(|swipe| swipe.origin.is_some())
    }

    #[must_use]
    pub fn closable(self) -> bool {
        self.variant() != ToastType::Loading
    }

    #[must_use]
    pub fn progress(self) -> f64 {
        f64::from(self.remaining_ms.get()) / f64::from(DISMISS_DELAY_MS)
    }

    pub fn update(self, variant: ToastType, title: String, description: String) {
        self.variant.set(variant);
        self.title.set(title);
        self.description.set(description);
        self.remaining_ms.set(DISMISS_DELAY_MS);
    }

    pub fn dismiss(self) {
        self.removed.set(true);
    }

    #[must_use]
    pub fn tick(self, elapsed_ms: u32, paused: bool) -> bool {
        self.mounted.set(true);

        if self.removed.get_untracked() {
            self.exit_ms.update(|exit_ms| *exit_ms = exit_ms.saturating_sub(elapsed_ms));
            return self.exit_ms.get_untracked() == 0;
        }

        let counting = !paused && !self.swipe.with_untracked(|swipe| swipe.origin.is_some());
        if counting && self.variant.get_untracked() != ToastType::Loading {
            self.remaining_ms
                .update(|remaining_ms| *remaining_ms = remaining_ms.saturating_sub(elapsed_ms));
            if self.remaining_ms.get_untracked() == 0 {
                self.dismiss();
            }
        }
        false
    }

    pub fn start_swipe(self, x: f64, y: f64, at: f64) {
        if self.removed.get_untracked() {
            return;
        }
        self.swipe.set(Swipe {
            origin: Some((x, y)),
            started_at: at,
            ..Swipe::default()
        });
    }

    pub fn move_swipe(self, x: f64, y: f64, positive_only: bool) {
        self.swipe.update(|swipe| {
            let Some((origin_x, origin_y)) = swipe.origin else {
                return;
            };
            let delta_x = x - origin_x;
            let delta_y = y - origin_y;

            if swipe.axis.is_none() {
                swipe.axis = swipe_axis(delta_x, delta_y);
            }

            match swipe.axis {
                Some(SwipeAxis::Horizontal) => swipe.amount_x = follow(delta_x, positive_only),
                Some(SwipeAxis::Vertical) => swipe.amount_y = follow(delta_y, positive_only),
                None => {}
            }
        });
    }

    pub fn end_swipe(self, at: f64) {
        let swipe = self.swipe.get_untracked();
        if swipe.origin.is_none() {
            return;
        }
        let amount = match swipe.axis {
            Some(SwipeAxis::Horizontal) => swipe.amount_x,
            _ => swipe.amount_y,
        };

        if should_dismiss(amount, at - swipe.started_at) {
            self.dismiss();
        }
        self.swipe.set(Swipe::default());
    }
}

#[must_use]
pub fn swipe_axis(delta_x: f64, delta_y: f64) -> Option<SwipeAxis> {
    if delta_x.abs() <= 1.0 && delta_y.abs() <= 1.0 {
        None
    } else if delta_x.abs() > delta_y.abs() {
        Some(SwipeAxis::Horizontal)
    } else {
        Some(SwipeAxis::Vertical)
    }
}

#[must_use]
pub fn dampen(delta: f64) -> f64 {
    delta / (1.5 + delta.abs() / 20.0)
}

#[must_use]
pub fn should_dismiss(swipe_amount: f64, elapsed_ms: f64) -> bool {
    let distance = swipe_amount.abs();
    distance >= SWIPE_THRESHOLD || distance / elapsed_ms > SWIPE_VELOCITY_THRESHOLD
}

fn follow(delta: f64, positive_only: bool) -> f64 {
    if positive_only && delta < 0.0 { dampen(delta) } else { delta }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    fn toast(variant: ToastType) -> ToastViewModel {
        ToastViewModel::new(0, variant, "Hello".to_owned(), String::new())
    }

    #[test]
    fn tick_dismisses_after_delay_then_finishes_after_exit() {
        let _owner = owner();
        let toast = toast(ToastType::Info);

        assert!(!toast.tick(DISMISS_DELAY_MS, false));
        assert!(toast.removed());

        assert!(toast.tick(EXIT_DURATION_MS, false));
    }

    #[test]
    fn paused_tick_keeps_toast() {
        let _owner = owner();
        let toast = toast(ToastType::Info);

        assert!(!toast.tick(DISMISS_DELAY_MS, true));

        assert!(!toast.removed());
    }

    #[test]
    fn loading_toast_never_times_out() {
        let _owner = owner();
        let toast = toast(ToastType::Loading);

        assert!(!toast.tick(DISMISS_DELAY_MS, false));

        assert!(!toast.removed());
    }

    #[test]
    fn update_changes_content() {
        let _owner = owner();
        let toast = toast(ToastType::Loading);

        toast.update(ToastType::Success, "Saved".to_owned(), "Account created".to_owned());

        assert_eq!((toast.variant(), toast.title()), (ToastType::Success, "Saved".to_owned()));
    }

    #[test]
    fn long_swipe_dismisses() {
        let _owner = owner();
        let toast = toast(ToastType::Info);

        toast.start_swipe(0.0, 0.0, 0.0);
        toast.move_swipe(60.0, 0.0, true);
        toast.end_swipe(1000.0);

        assert!(toast.removed());
    }

    #[test]
    fn short_slow_swipe_springs_back() {
        let _owner = owner();
        let toast = toast(ToastType::Info);

        toast.start_swipe(0.0, 0.0, 0.0);
        toast.move_swipe(10.0, 0.0, true);
        toast.end_swipe(1000.0);

        assert!(!toast.removed());
        assert_eq!(toast.swipe(), Swipe::default());
    }

    #[test]
    fn wrong_direction_swipe_is_dampened() {
        let _owner = owner();
        let toast = toast(ToastType::Info);

        toast.start_swipe(0.0, 0.0, 0.0);
        toast.move_swipe(-40.0, 0.0, true);

        assert!(toast.swipe().amount_x > -40.0);
    }

    #[test]
    fn swipe_axis_locks_to_dominant_direction() {
        assert_eq!(swipe_axis(0.5, 0.5), None);
        assert_eq!(swipe_axis(10.0, 3.0), Some(SwipeAxis::Horizontal));
        assert_eq!(swipe_axis(2.0, -8.0), Some(SwipeAxis::Vertical));
    }

    #[test]
    fn swipe_dismisses_by_distance_or_velocity() {
        assert!(should_dismiss(45.0, 1000.0));
        assert!(should_dismiss(20.0, 100.0));
        assert!(!should_dismiss(20.0, 1000.0));
    }
}
