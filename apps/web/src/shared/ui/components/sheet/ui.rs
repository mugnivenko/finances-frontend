use icons::X;
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use tw_merge::tw_merge;

use super::{Button, ButtonSize, ButtonVariant, SheetViewModel};

mod components {
    use leptos::prelude::*;
    use leptos_ui::clx;

    clx! {SheetHeader, div, "flex flex-col gap-0.5 p-4"}
    clx! {SheetTitle, h2, "font-bold text-2xl"}
    clx! {SheetDescription, p, "text-muted-foreground"}
    clx! {SheetBody, div, "flex flex-col gap-4"}
    clx! {SheetFooter, footer, "mt-auto flex flex-col gap-2 p-4"}
}

pub use components::*;

#[component]
pub fn Sheet(model: SheetViewModel, children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <Provider value=model>
            <div data-name="Sheet" class=class>
                {children()}
            </div>
        </Provider>
    }
}

#[component]
pub fn SheetTrigger(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Default)] size: ButtonSize,
) -> impl IntoView {
    let model = expect_context::<SheetViewModel>();

    view! {
        <Button class=class variant=variant size=size on:click=move |_| model.open()>
            {children()}
        </Button>
    }
}

#[component]
pub fn SheetClose(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Default)] size: ButtonSize,
) -> impl IntoView {
    let model = expect_context::<SheetViewModel>();

    view! {
        <Button
            class=class
            variant=variant
            size=size
            attr:aria-label="Close sheet"
            on:click=move |_| model.close()
        >
            {children()}
        </Button>
    }
}

#[component]
pub fn SheetContent(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(default = SheetDirection::Right)] direction: SheetDirection,
) -> impl IntoView {
    let model = expect_context::<SheetViewModel>();
    let close = move |_| model.close();

    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" && model.is_open_untracked() {
            event.prevent_default();
            model.close();
        }
    });
    on_cleanup(move || escape.remove());

    Effect::new(move |_| {
        lock_body_scroll(model.is_open());
        on_cleanup(|| lock_body_scroll(false));
    });

    let state = move || if model.is_open() { "open" } else { "closed" };

    let content_class = move || {
        tw_merge!(
            "fixed z-100 bg-card shadow-lg p-6 transition-transform duration-300 overflow-y-auto overscroll-y-contain",
            direction.initial_position(),
            if model.is_open() {
                direction.open_class()
            } else {
                direction.closed_class()
            },
            model.is_closed().then_some("pointer-events-none"),
            class.clone()
        )
    };

    let close_button_class = tw_merge!(
        "absolute top-4 right-4 p-1 rounded-sm focus:ring-2 focus:ring-offset-2 focus:outline-none [&_svg:not([class*='size-'])]:size-4 focus:ring-ring",
        model.hides_close_button().then_some("hidden")
    );

    view! {
        <div
            data-name="SheetBackdrop"
            class="fixed inset-0 transition-opacity duration-200 z-60 bg-black/50 data-[state=closed]:pointer-events-none data-[state=closed]:opacity-0 data-[state=open]:opacity-100"
            data-state=state
            on:click=close
        />

        <div
            data-name="SheetContent"
            role="dialog"
            aria-modal="true"
            class=content_class
            data-direction=direction.as_ref().to_owned()
            data-state=state
        >
            <button type="button" class=close_button_class aria-label="Close sheet" on:click=close>
                <X />
            </button>

            {children()}
        </div>
    }
}

fn lock_body_scroll(locked: bool) {
    if let Some(body) = document().body() {
        let _ = body.style().set_property("overflow", if locked { "hidden" } else { "" });
    }
}

#[derive(Clone, Copy, strum::AsRefStr)]
pub enum SheetDirection {
    Right,
    Left,
    Top,
    Bottom,
}

impl SheetDirection {
    fn open_class(self) -> &'static str {
        match self {
            SheetDirection::Right | SheetDirection::Left => "translate-x-0",
            SheetDirection::Top | SheetDirection::Bottom => "translate-y-0",
        }
    }

    fn closed_class(self) -> &'static str {
        match self {
            SheetDirection::Right => "translate-x-full",
            SheetDirection::Left => "-translate-x-full",
            SheetDirection::Top => "-translate-y-full",
            SheetDirection::Bottom => "translate-y-full",
        }
    }

    fn initial_position(self) -> &'static str {
        match self {
            SheetDirection::Right => "top-0 right-0 h-full w-[400px]",
            SheetDirection::Left => "top-0 left-0 h-full w-[400px]",
            SheetDirection::Top => "top-0 left-0 w-full h-[400px]",
            SheetDirection::Bottom => "bottom-0 left-0 w-full h-[400px]",
        }
    }
}
