use std::fmt::Display;

use lucide_leptos::{ArrowDownWideNarrow, ArrowUpNarrowWide, ChevronDown, CircleX, EyeOff, PanelLeft, PanelLeftClose};
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use tw_merge::tw_merge;

use crate::shared::ui::{
    DataGridColumn, DataGridColumnViewModel, DataGridViewModel, DropdownMenu, DropdownMenuAction, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger, DropdownMenuViewModel,
    GridHeaderCell, GridPinnedHeaderCell, SortDirection,
};

#[component]
pub fn TableSeparator(
    #[prop(default = 60)] valuemin: i32,
    #[prop(default = 800)] valuemax: i32,
    valuenow: i32,
    #[prop(into)] aria_label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let class = tw_merge!(
        "absolute top-0 -right-px z-50 w-0.5 h-full opacity-0 transition-opacity select-none hover:opacity-100 focus:outline-none cursor-ew-resize touch-none bg-border after:absolute after:inset-y-0 after:left-1/2 after:h-full after:w-[18px] after:-translate-x-1/2 after:content-[''] hover:bg-primary focus:bg-primary",
        class
    );

    view! {
        <div
            role="separator"
            class=class
            aria-orientation="vertical"
            aria-label=aria_label
            aria-valuenow=valuenow.to_string()
            aria-valuemin=valuemin.to_string()
            aria-valuemax=valuemax.to_string()
            tabindex="0"
        ></div>
    }
}

#[component]
pub fn PinnableSortableHeaderCell<C: DataGridColumn>(
    column: DataGridColumnViewModel<C>,
    #[prop(into)] label: String,
    #[prop(optional)] pinned: bool,
) -> impl IntoView {
    let menu = DropdownMenuViewModel::new(column.menu_id(pinned));
    let separator_label = format!("Resize {label} column");
    let sorting = move || {
        column.sort().map(|sort| {
            let sorted = move || column.is_sorted();
            let clear = move |_: MouseEvent| column.clear_sort();
            view! {
            <DropdownMenuRadioGroup value=sort>
                <DropdownMenuRadioItem value=SortDirection::Asc>
                    <ArrowUpNarrowWide attr:class="text-muted-foreground" />
                    <span>"Sort asc"</span>
                </DropdownMenuRadioItem>
                <DropdownMenuRadioItem value=SortDirection::Desc>
                    <ArrowDownWideNarrow attr:class="text-muted-foreground" />
                    <span>"Sort desc"</span>
                </DropdownMenuRadioItem>
            </DropdownMenuRadioGroup>
            <Show when=sorted>
                <DropdownMenuItem>
                    <DropdownMenuAction on:click=clear>
                        <CircleX attr:class="text-muted-foreground" />
                        <span>"Remove sort"</span>
                    </DropdownMenuAction>
                </DropdownMenuItem>
            </Show>
            }
        })
    };
    let pinning = move || {
        if pinned {
            view! {
                <DropdownMenuAction on:click=move |_: MouseEvent| column.unpin()>
                    <PanelLeftClose attr:class="text-muted-foreground" />
                    <span>"Unpin from left"</span>
                </DropdownMenuAction>
            }
            .into_any()
        } else {
            view! {
                <DropdownMenuAction on:click=move |_: MouseEvent| column.pin()>
                    <PanelLeft attr:class="text-muted-foreground" />
                    <span>"Pin to left"</span>
                </DropdownMenuAction>
            }
            .into_any()
        }
    };
    let hiding = move || {
        column.can_hide().then(|| {
            view! {
            <DropdownMenuGroup>
                <DropdownMenuItem>
                    <DropdownMenuAction on:click=move |_: MouseEvent| column.hide()>
                        <EyeOff attr:class="text-muted-foreground" />
                        <span>"Hide column"</span>
                    </DropdownMenuAction>
                </DropdownMenuItem>
            </DropdownMenuGroup>
            }
        })
    };

    view! {
        <DropdownMenu model=menu>
            <DropdownMenuTrigger class="flex gap-2 justify-between items-center p-2 w-full h-full text-sm rounded-none border-0 shadow-none [&_svg]:size-4 hover:bg-accent/40">
                <div class="flex flex-1 gap-1.5 items-center min-w-0">
                    <span class="truncate">{label}</span>
                </div>
                <ChevronDown attr:class="shrink-0 text-muted-foreground" />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                {sorting}
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>{pinning}</DropdownMenuItem>
                </DropdownMenuGroup>
                {hiding}
            </DropdownMenuContent>
        </DropdownMenu>
        <TableSeparator valuenow=column.width() aria_label=separator_label />
    }
}

#[component]
pub fn GenericGridHeader<C: DataGridColumn + Display>(
    grid: DataGridViewModel<C>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let pinned_columns = move || grid.pinned_visible_columns();
    let scrolling_columns = move || C::pinnable_columns().to_vec();
    let pinned_header = move |(column, width): (C, i32)| {
        let label = column.to_string();
        let column = DataGridColumnViewModel::new(grid, column);
        view! {
            <GridPinnedHeaderCell left=column.left_position() width=width>
                <PinnableSortableHeaderCell column=column label=label pinned=true />
            </GridPinnedHeaderCell>
        }
    };
    let scrolling_header = move |(column, _): (C, i32)| {
        let label = column.to_string();
        let column = DataGridColumnViewModel::new(grid, column);
        view! {
            <GridHeaderCell
                colindex=column.colindex()
                column=column.name()
                visible=Signal::derive(move || column.is_scrolling())
                sort=Signal::derive(move || column.sort_direction())
            >
                <PinnableSortableHeaderCell column=column label=label />
            </GridHeaderCell>
        }
    };

    view! {
        <div role="rowgroup" class="grid sticky top-0 z-10 border-b bg-background">
            <div role="row" aria-rowindex="1" tabindex="-1" class="flex w-full">
                {children.map(|leading| leading())}
                <For each=pinned_columns key=|(column, _)| *column children=pinned_header />
                <For each=scrolling_columns key=|(column, _)| *column children=scrolling_header />
            </div>
        </div>
    }
}
