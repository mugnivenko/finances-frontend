use leptos::prelude::*;

use crate::shared::model::AppRoute;
use crate::widgets::header::{BreadcrumbsViewModel, Crumb};

#[derive(Clone, Copy)]
pub struct HomeViewModel {
    count: RwSignal<u32>,
}

impl HomeViewModel {
    #[must_use]
    pub fn new(breadcrumbs: BreadcrumbsViewModel) -> Self {
        breadcrumbs.set_trail(vec![Crumb::page(AppRoute::Home.label())]);

        Self { count: RwSignal::new(0) }
    }

    #[must_use]
    pub fn count(self) -> Signal<u32> {
        self.count.into()
    }

    pub fn increment(self) {
        self.count.update(|count| *count += 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    #[test]
    fn sets_breadcrumbs() {
        let _owner = owner();
        let breadcrumbs = BreadcrumbsViewModel::new();

        let _model = HomeViewModel::new(breadcrumbs);

        let labels: Vec<String> = breadcrumbs.trail().into_iter().map(|crumb| crumb.label).collect();
        assert_eq!(labels, ["Overview"]);
    }

    #[test]
    fn increment_adds_one() {
        let _owner = owner();
        let model = HomeViewModel::new(BreadcrumbsViewModel::new());

        model.increment();

        assert_eq!(model.count().get_untracked(), 1);
    }
}
