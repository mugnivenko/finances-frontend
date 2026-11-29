#![expect(
    clippy::expl_impl_clone_on_copy,
    reason = "tw_merge's TwVariant derive implements Clone by hand on Copy enums"
)]

use leptos::ev::{MouseEvent, PointerEvent};
use leptos::prelude::*;
use leptos_ui::variants;
use lucide_leptos::{Check, CircleAlert, Info, LoaderCircle, TriangleAlert, X};

use super::{ToastType, ToastViewModel};
use components::{
    ToastCloseButton, ToastContent, ToastDescriptionText, ToastHeader, ToastIconSlot, ToastProgressBar, ToastProgressTrack, ToastTitleText,
};

mod components {
    use leptos::prelude::*;
    use leptos_ui::{clx, void};

    clx! {ToastIconSlot, div, "flex items-center justify-center w-5 h-5 shrink-0 mr-3"}
    clx! {ToastContent, div, "flex-1"}
    clx! {ToastHeader, div, "flex items-center gap-2"}
    clx! {ToastTitleText, h3, "font-semibold text-base leading-[1.4] flex-1"}
    clx! {ToastDescriptionText, p, "text-sm leading-[1.5] opacity-90 mt-1"}
    clx! {ToastCloseButton, button, "w-5 h-5 flex items-center justify-center border-none bg-transparent text-current opacity-70 cursor-pointer transition-opacity duration-150 shrink-0 p-0 ml-auto hover:opacity-100"}
    clx! {ToastProgressTrack, div, "absolute bottom-0 inset-x-0 h-[3px] bg-black/10 overflow-hidden rounded-b-lg"}
    void! {ToastProgressBar, div, "h-full w-full bg-current opacity-30 origin-left scale-x-(--progress) transition-[scale] duration-100 ease-linear"}
}

variants! {
    ToastRoot {
        base: "p-5 shadow-lg border rounded-lg cursor-grab absolute w-full max-w-96 touch-none flex items-start gap-3 toast-stack toast-transition toast-states",
        variants: {
            variant: {
                Default: "bg-background text-foreground border-border",
                Success: "bg-success text-success-foreground border-success",
                Error: "bg-destructive text-destructive-foreground border-destructive",
                Warning: "bg-warning text-warning-foreground border-warning",
                Info: "bg-info text-info-foreground border-info",
                Loading: "bg-background text-foreground border-border",
            },
            size: {
                Bottom: "bottom-0",
                Top: "top-0",
            }
        },
        component: {
            element: li
        }
    }
}

impl From<ToastType> for ToastRootVariant {
    fn from(variant: ToastType) -> Self {
        match variant {
            ToastType::Default => Self::Default,
            ToastType::Success => Self::Success,
            ToastType::Error => Self::Error,
            ToastType::Warning => Self::Warning,
            ToastType::Info => Self::Info,
            ToastType::Loading => Self::Loading,
        }
    }
}

#[component]
pub fn Toast(
    toast: ToastViewModel,
    #[prop(into)] index: Signal<usize>,
    #[prop(into)] visible: Signal<bool>,
    top: bool,
    positive_only_swipe: bool,
) -> impl IntoView {
    let edge = if top { ToastRootSize::Top } else { ToastRootSize::Bottom };
    let lift = if top { 1 } else { -1 };

    let style = move || {
        let swipe = toast.swipe();
        format!(
            "--index: {}; --lift: {lift}; --swipe-amount-x: {}px; --swipe-amount-y: {}px; --progress: {};",
            index.get(),
            swipe.amount_x,
            swipe.amount_y,
            toast.progress()
        )
    };
    let variant_name = move || toast.variant().to_string();
    let offscreen = move || toast.offscreen().to_string();
    let swiping = move || toast.swiping().to_string();
    let shown = move || visible.get().to_string();
    let role = move || matches!(toast.variant(), ToastType::Error).then_some("alert");

    let start_swipe = move |event: PointerEvent| {
        toast.start_swipe(f64::from(event.client_x()), f64::from(event.client_y()), event.time_stamp());
    };
    let move_swipe = move |event: PointerEvent| {
        toast.move_swipe(f64::from(event.client_x()), f64::from(event.client_y()), positive_only_swipe);
    };
    let end_swipe = move |event: PointerEvent| toast.end_swipe(event.time_stamp());

    let root = move || {
        let variant = ToastRootVariant::from(toast.variant());

        view! {
        <ToastRoot
            variant=variant
            size=edge
            attr:style=style            attr:data-toast="true"
            attr:data-variant=variant_name
            attr:data-offscreen=offscreen
            attr:data-swiping=swiping
            attr:data-visible=shown
            attr:role=role
            on:pointerdown=start_swipe
            on:pointermove=move_swipe
            on:pointerup=end_swipe
            on:pointercancel=end_swipe
        >
            <ToastIcon toast />
            <ToastContent>
                <ToastHeader>
                    <ToastTitle toast />
                    <ToastClose toast />
                </ToastHeader>
                <ToastDescription toast />
            </ToastContent>
            <ToastProgress />
        </ToastRoot>
        }
    };

    view! { {root} }
}

#[component]
fn ToastIcon(toast: ToastViewModel) -> impl IntoView {
    let icon = move || toast_icon(toast.variant());

    view! { <ToastIconSlot attr:data-icon="true">{icon}</ToastIconSlot> }
}

#[component]
fn ToastTitle(toast: ToastViewModel) -> impl IntoView {
    let title = move || toast.title();

    view! { <ToastTitleText>{title}</ToastTitleText> }
}

#[component]
fn ToastDescription(toast: ToastViewModel) -> impl IntoView {
    let description = move || toast.description();
    let has_description = move || !toast.description().is_empty();

    view! {
        <Show when=has_description>
            <ToastDescriptionText>{description}</ToastDescriptionText>
        </Show>
    }
}

#[component]
fn ToastClose(toast: ToastViewModel) -> impl IntoView {
    let closable = move || toast.closable();
    let dismiss = move |event: MouseEvent| {
        event.stop_propagation();
        toast.dismiss();
    };

    view! {
        <Show when=closable>
            <ToastCloseButton attr:data-close-button="true" attr:aria-label="Close toast" attr:r#type="button" on:click=dismiss>
                <X />
            </ToastCloseButton>
        </Show>
    }
}

#[component]
fn ToastProgress() -> impl IntoView {
    view! {
        <ToastProgressTrack attr:data-duration-track="true">
            <ToastProgressBar attr:data-duration-progress="true" />
        </ToastProgressTrack>
    }
}

fn toast_icon(variant: ToastType) -> AnyView {
    match variant {
        ToastType::Default => ().into_any(),
        ToastType::Success => view! { <Check /> }.into_any(),
        ToastType::Error => view! { <CircleAlert /> }.into_any(),
        ToastType::Warning => view! { <TriangleAlert /> }.into_any(),
        ToastType::Info => view! { <Info /> }.into_any(),
        ToastType::Loading => view! { <LoaderCircle attr:class="animate-spin" /> }.into_any(),
    }
}
