use leptos::prelude::*;

use crate::app::providers::AppServices;
use crate::pages::not_found::{NotFoundPage, NotFoundViewModel};

#[component]
pub fn NotFoundRoute() -> impl IntoView {
    let AppServices { breadcrumbs, .. } = expect_context::<AppServices>();

    let model = NotFoundViewModel::new(breadcrumbs);

    view! { <NotFoundPage model /> }
}
