use leptos::prelude::*;

pub const ROW_HEIGHT: usize = 36;
const OVERSCAN_ROWS: usize = 5;
const INITIAL_VIEWPORT_HEIGHT: usize = 800;

#[derive(Clone, Copy)]
pub struct VirtualScrollViewModel {
    total_rows: Signal<usize>,
    scroll_top: RwSignal<usize>,
    viewport_height: RwSignal<usize>,
}

impl VirtualScrollViewModel {
    #[must_use]
    pub fn new(total_rows: Signal<usize>) -> Self {
        Self {
            total_rows,
            scroll_top: RwSignal::new(0),
            viewport_height: RwSignal::new(INITIAL_VIEWPORT_HEIGHT),
        }
    }

    pub fn handle_scroll(self, scroll_top: usize, viewport_height: usize) {
        self.scroll_top.set(scroll_top);
        self.viewport_height.set(viewport_height);
    }

    #[must_use]
    pub fn start_index(self) -> usize {
        (self.scroll_top.get() / ROW_HEIGHT).saturating_sub(OVERSCAN_ROWS)
    }

    #[must_use]
    pub fn end_index(self) -> usize {
        let last_visible = (self.scroll_top.get() + self.viewport_height.get()).div_ceil(ROW_HEIGHT);
        (last_visible + OVERSCAN_ROWS).min(self.total_rows.get())
    }

    #[must_use]
    pub fn total_height(self) -> usize {
        self.total_rows.get() * ROW_HEIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    #[test]
    fn renders_first_screen_with_overscan() {
        let _owner = owner();
        let scroll = VirtualScrollViewModel::new(Signal::stored(1000));
        scroll.handle_scroll(0, 360);

        assert_eq!(scroll.start_index(), 0);
        assert_eq!(scroll.end_index(), 15);
        assert_eq!(scroll.total_height(), 36_000);
    }

    #[test]
    fn window_follows_scroll_position() {
        let _owner = owner();
        let scroll = VirtualScrollViewModel::new(Signal::stored(1000));
        scroll.handle_scroll(3600, 360);

        assert_eq!(scroll.start_index(), 95);
        assert_eq!(scroll.end_index(), 115);
    }

    #[test]
    fn window_never_exceeds_row_count() {
        let _owner = owner();
        let scroll = VirtualScrollViewModel::new(Signal::stored(3));

        assert_eq!(scroll.end_index(), 3);
    }
}
