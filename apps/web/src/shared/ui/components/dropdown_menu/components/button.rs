use leptos::prelude::*;
use tw_merge::tw_merge;

use crate::shared::ui::DropdownMenuViewModel;

#[component]
pub fn MenuButton(
    children: Children,
    #[prop(default = "menuitem")] role: &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let model = expect_context::<DropdownMenuViewModel>();
    let class = tw_merge!(
        "inline-flex gap-2 items-center w-full rounded-sm px-2 py-1.5 text-sm text-left cursor-pointer outline-none transition-colors duration-200 text-popover-foreground hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground [&_svg:not([class*='size-'])]:size-4",
        class
    );

    view! {
        <button r#type="button" role=role class=class popovertarget=model.id() popovertargetaction="hide">
            {children()}
        </button>
    }
}
