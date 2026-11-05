use leptos::prelude::*;
use leptos_router::{NavigateOptions, hooks::use_navigate};

use super::AppRoute;

use crate::shared::lib::Navigator;

#[derive(Clone, Copy)]
pub struct RouterNavigator {
    navigate: StoredValue<Box<dyn Fn(&str, NavigateOptions)>, LocalStorage>,
}

impl RouterNavigator {
    #[must_use]
    pub fn new() -> Self {
        let navigate = use_navigate();
        Self {
            navigate: StoredValue::new_local(Box::new(navigate)),
        }
    }
}

impl Default for RouterNavigator {
    fn default() -> Self {
        Self::new()
    }
}

impl Navigator for RouterNavigator {
    fn navigate(self, route: AppRoute) {
        self.navigate
            .with_value(|navigate| navigate(route.path(), NavigateOptions::default()));
    }
}
