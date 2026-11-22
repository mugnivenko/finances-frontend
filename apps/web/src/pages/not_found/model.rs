use crate::shared::model::AppRoute;
use crate::widgets::header::BreadcrumbsViewModel;

#[derive(Clone, Copy)]
pub struct NotFoundViewModel;

impl NotFoundViewModel {
    #[must_use]
    pub fn new(breadcrumbs: BreadcrumbsViewModel) -> Self {
        breadcrumbs.clear();

        Self
    }

    #[must_use]
    pub fn title(self) -> &'static str {
        "Page not found"
    }

    #[must_use]
    pub fn home_label(self) -> &'static str {
        AppRoute::Home.label()
    }

    #[must_use]
    pub fn home_path(self) -> String {
        AppRoute::Home.path()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;
    use crate::widgets::header::Crumb;

    #[test]
    fn clears_breadcrumbs() {
        let _owner = owner();
        let breadcrumbs = BreadcrumbsViewModel::new();
        breadcrumbs.set_trail(vec![Crumb::page("Accounts")]);

        let _model = NotFoundViewModel::new(breadcrumbs);

        assert!(breadcrumbs.trail().is_empty());
    }
}
