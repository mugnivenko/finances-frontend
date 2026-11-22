use std::time::Duration;

use leptos::prelude::*;
use tw_merge::tw_merge;

use super::super::toast::{Toast, ToastViewModel};
use super::SonnerViewModel;

const TICK_MS: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, strum::Display)]
pub enum SonnerPosition {
    TopLeft,
    TopCenter,
    TopRight,
    #[default]
    BottomRight,
    BottomCenter,
    BottomLeft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, strum::Display)]
pub enum SonnerDirection {
    TopDown,
    #[default]
    BottomUp,
}

#[component]
pub fn SonnerContainer(
    children: Children,
    #[prop(into, optional)] class: String,
    #[prop(optional)] position: SonnerPosition,
) -> impl IntoView {
    let merged_class = tw_merge!("toast__container fixed z-50 pointer-events-none", class);

    view! {
        <div class=merged_class data-position=position.to_string() role="status" aria-live="polite">
            {children()}
        </div>
    }
}

#[component]
pub fn SonnerList(
    children: Children,
    #[prop(into, optional)] class: String,
    #[prop(optional)] position: SonnerPosition,
    #[prop(optional)] direction: SonnerDirection,
    #[prop(into)] expanded: Signal<bool>,
) -> impl IntoView {
    let merged_class = tw_merge!(
        "group/toaster flex relative flex-col opacity-100 gap-[15px] h-[100px] w-[400px] empty:size-0 pointer-events-none [&>*]:pointer-events-auto",
        class
    );
    let expanded = move || expanded.get().to_string();

    view! {
        <ol
            class=merged_class            data-sonner-toaster="true"
            data-position=position.to_string()
            data-expanded=expanded
            data-direction=direction.to_string()
        >
            {children()}
        </ol>
    }
}

#[component]
pub fn SonnerToaster(model: SonnerViewModel) -> impl IntoView {
    let position = model.position();
    let direction = if model.top() {
        SonnerDirection::TopDown
    } else {
        SonnerDirection::BottomUp
    };
    let container_class = container_class(position);

    Effect::new(move |_| {
        let ticker = set_interval_with_handle(move || model.tick(TICK_MS), Duration::from_millis(u64::from(TICK_MS)));
        on_cleanup(move || {
            if let Ok(handle) = ticker {
                handle.clear();
            }
        });
    });

    let toasts = move || model.toasts();
    let key = |toast: &ToastViewModel| toast.id();
    let item = move |toast: ToastViewModel| toast_view(model, toast);
    let expanded = Signal::derive(move || model.expanded());
    let count = move || format!("--toasts: {};", model.count());
    let expand = move |_| model.expand();
    let collapse = move |_| model.collapse();
    let focus = move |_| model.expand();
    let blur = move |_| model.collapse();

    view! {
        <SonnerContainer class=container_class position=position>
            <SonnerList
                position=position
                direction=direction
                expanded=expanded
                attr:style=count
                on:mouseenter=expand
                on:mouseleave=collapse
                on:focusin=focus
                on:focusout=blur
            >
                <For each=toasts key=key children=item />
            </SonnerList>
        </SonnerContainer>
    }
}

fn toast_view(model: SonnerViewModel, toast: ToastViewModel) -> impl IntoView {
    let id = toast.id();
    let index = Signal::derive(move || model.index(id));
    let visible = Signal::derive(move || model.visible(id));

    view! {
        <Toast
            toast
            index
            visible
            top=model.top()
            positive_only_swipe=model.positive_only_swipe()
        />
    }
}

fn container_class(position: SonnerPosition) -> &'static str {
    match position {
        SonnerPosition::TopLeft => "left-6 top-6",
        SonnerPosition::TopRight => "right-6 top-6",
        SonnerPosition::TopCenter => "left-1/2 -translate-x-1/2 top-6",
        SonnerPosition::BottomCenter => "left-1/2 -translate-x-1/2 bottom-6",
        SonnerPosition::BottomLeft => "left-6 bottom-6",
        SonnerPosition::BottomRight => "right-6 bottom-6",
    }
}
