#![expect(clippy::must_use_candidate, reason = "Leptos #[component] drops #[must_use]")]

use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{Router, Routes};

use crate::widgets::header::{AppHeader, BreadcrumbsViewModel};
use crate::widgets::sidebar::{Sidebar, SidebarViewModel};

use crate::shared::ui::{SidenavInset, SidenavWrapper, SonnerOptions, SonnerPosition, SonnerToaster, SonnerViewModel};

mod providers;
mod routes;

use providers::AppServices;

use routes::accounts::AccountsRoutes;
use routes::expenses::ExpensesRoutes;
use routes::home::HomeRoute;
use routes::not_found::NotFoundRoute;

#[must_use]
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body class="h-svh">
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    let sidebar = SidebarViewModel::new();
    let toaster = SonnerViewModel::new(SonnerOptions {
        position: SonnerPosition::TopRight,
        ..SonnerOptions::default()
    });
    let breadcrumbs = BreadcrumbsViewModel::new();
    provide_context(AppServices {
        notifier: toaster,
        breadcrumbs,
    });

    view! {
        <Stylesheet id="leptos" href="/pkg/frontend.css"/>

        <Title text="Welcome to Leptos"/>

        <Router>
            <SidenavWrapper model=sidebar.desktop()>
                <Sidebar model=sidebar/>
                <SidenavInset>
                    <AppHeader sidebar breadcrumbs/>
                    <main class="p-4">
                        <Routes fallback=|| view! { <NotFoundRoute/> }>
                            <HomeRoute/>
                            <AccountsRoutes/>
                            <ExpensesRoutes/>
                        </Routes>
                    </main>
                </SidenavInset>
            </SidenavWrapper>
        </Router>
        <SonnerToaster model=toaster />
    }
}

