use leptos::context::Provider;
use leptos::prelude::*;
use leptos_ui::clx;
use tw_merge::tw_merge;

use super::{ToggleGroupOptions, ToggleGroupOrientation, ToggleGroupValue, ToggleGroupVariant, ToggleGroupViewModel};

clx! {ToggleGroupAction, a, "inline-flex gap-2 justify-center items-center p-0 text-sm font-medium whitespace-nowrap rounded-sm transition-all outline-none disabled:opacity-50 disabled:pointer-events-none [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 shrink-0 [&_svg]:shrink-0 aria-invalid:ring-destructive/20 aria-invalid:border-destructive size-6 dark:aria-invalid:ring-destructive/40 dark:hover:bg-accent/50 hover:bg-accent hover:text-accent-foreground focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px]"}

#[component]
pub fn ToggleGroup(
    children: Children,
    values: Vec<ToggleGroupValue>,
    #[prop(into)] value: Signal<Option<String>>,
    #[prop(into)] on_change: Callback<String>,
    #[prop(into)] label: String,
    #[prop(optional)] variant: ToggleGroupVariant,
    #[prop(optional)] orientation: ToggleGroupOrientation,
    #[prop(default = 1)] spacing: i32,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let model = ToggleGroupViewModel::new(
        values,
        ToggleGroupOptions {
            variant,
            orientation,
            spacing,
            disabled,
        },
        value,
        on_change,
    );
    let gap_style = if model.is_grouped() {
        "gap: 0px".to_owned()
    } else {
        format!("gap: {}rem", f64::from(model.spacing()) * 0.25)
    };
    let (direction, orientation) = match model.orientation() {
        ToggleGroupOrientation::Horizontal => ("", "Horizontal"),
        ToggleGroupOrientation::Vertical => ("flex-col", "Vertical"),
    };
    let (shadow, variant) = match model.variant() {
        ToggleGroupVariant::Default => ("", "Default"),
        ToggleGroupVariant::Outline => ("shadow-xs", "Outline"),
    };
    let class = tw_merge!("flex items-center rounded-md group/toggle-group w-fit", direction, shadow, class);

    view! {
        <Provider value=model>
            <div
                role="radiogroup"
                aria-label=label
                class=class
                style=gap_style
                data-variant=variant
                data-orientation=orientation
                data-spacing=model.spacing().to_string()
            >
                {children()}
            </div>
        </Provider>
    }
}
