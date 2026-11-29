use leptos::prelude::*;
use tw_merge::tw_merge;

use super::MenuButton;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DropdownMenuActionVariant {
    #[default]
    Default,
    Destructive,
}

impl DropdownMenuActionVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Destructive => {
                "text-destructive hover:bg-destructive/10 hover:text-destructive focus-visible:bg-destructive/10 focus-visible:text-destructive"
            }
        }
    }
}

#[component]
pub fn DropdownMenuAction(
    children: Children,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional)] variant: DropdownMenuActionVariant,
) -> impl IntoView {
    let class = tw_merge!(variant.class(), class);

    match href {
        Some(href) => {
            let class = tw_merge!(
                "inline-flex gap-2 items-center w-full rounded-sm px-2 py-1.5 text-sm outline-none transition-colors duration-200 text-popover-foreground hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground [&_svg:not([class*='size-'])]:size-4",
                class
            );
            view! {
                <a role="menuitem" class=class href=href>
                    {children()}
                </a>
            }
            .into_any()
        }
        None => view! { <MenuButton class=class>{children()}</MenuButton> }.into_any(),
    }
}
