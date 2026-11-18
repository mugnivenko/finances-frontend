#![expect(clippy::must_use_candidate, reason = "Leptos #[component] drops #[must_use]")]

use leptos::prelude::*;
use leptos_meta::{MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};

use lucide_leptos::PanelLeft;

use crate::routes::accounts::AccountsRoutes;
use crate::routes::expenses::ExpensesRoutes;

use crate::widgets::sidebar::{Sidebar, SidebarMobileSheet, SidebarViewModel};

use crate::shared::model::AppRoute;
use crate::shared::ui::{
    Button, SidenavInset, SidenavTrigger, SidenavWrapper, SonnerOptions, SonnerPosition, SonnerToaster, SonnerViewModel,
};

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
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    let sidebar = SidebarViewModel::new();
    let toaster = SonnerViewModel::new(SonnerOptions {
        position: SonnerPosition::TopRight,
        ..SonnerOptions::default()
    });
    provide_context(toaster);

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/frontend.css"/>

        // sets the document title
        <Title text="Welcome to Leptos"/>

        // content for this welcome page
        <Router>
            <SidenavWrapper model=sidebar.desktop()>
                <Sidebar model=sidebar/>
                <SidenavInset>
                    <header class="flex items-center h-12 px-4 border-b">
                        <SidebarMobileSheet model=sidebar/>
                        <div class="hidden md:flex">
                            <SidenavTrigger>
                                <PanelLeft/>
                            </SidenavTrigger>
                        </div>
                    </header>
                    <main class="p-4">
                        <Routes fallback=|| "Page not found.".into_view()>
                            <Route path=AppRoute::Home view=HomePage/>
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

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    // Creates a reactive value to update the button
    let count = RwSignal::new(0);
    let on_click = move |_| *count.write() += 1;

    view! {
        <h1>"Welcome to Leptos!"</h1>
        <Button on:click=on_click>"Click Me: " {count}</Button>
    }
}
