use leptos::prelude::*;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Crumb {
    pub label: String,
    pub href: Option<String>,
}

impl Crumb {
    #[must_use]
    pub fn link(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
        }
    }

    #[must_use]
    pub fn page(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct BreadcrumbsViewModel {
    trail: RwSignal<Vec<Crumb>>,
}

impl BreadcrumbsViewModel {
    #[must_use]
    pub fn new() -> Self {
        Self {
            trail: RwSignal::new(Vec::new()),
        }
    }

    pub fn set_trail(self, crumbs: Vec<Crumb>) {
        self.trail.set(crumbs);
    }

    pub fn clear(self) {
        self.trail.set(Vec::new());
    }

    #[must_use]
    pub fn trail(self) -> Vec<Crumb> {
        self.trail.get()
    }
}

impl Default for BreadcrumbsViewModel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::lib::testing::owner;

    fn labels(model: BreadcrumbsViewModel) -> Vec<String> {
        model
            .trail
            .with_untracked(|trail| trail.iter().map(|crumb| crumb.label.clone()).collect())
    }

    #[test]
    fn starts_empty() {
        let _owner = owner();
        let model = BreadcrumbsViewModel::new();

        assert_eq!(labels(model), Vec::<String>::new());
    }

    #[test]
    fn set_trail_replaces_trail() {
        let _owner = owner();
        let model = BreadcrumbsViewModel::new();
        model.set_trail(vec![Crumb::page("Old")]);

        model.set_trail(vec![Crumb::link("Overview", "/"), Crumb::page("Accounts")]);

        assert_eq!(labels(model), ["Overview", "Accounts"]);
    }

    #[test]
    fn clear_empties_trail() {
        let _owner = owner();
        let model = BreadcrumbsViewModel::new();
        model.set_trail(vec![Crumb::page("Accounts")]);

        model.clear();

        assert_eq!(labels(model), Vec::<String>::new());
    }
}
