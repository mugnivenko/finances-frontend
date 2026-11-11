use std::hash::Hash;

use leptos::ev::Event;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use tw_merge::tw_merge;

use super::VirtualScrollViewModel;
use crate::shared::ui::Grid;

#[component]
pub fn VirtualizedGrid(
    children: Children,
    #[prop(into)] total_rows: Signal<usize>,
    #[prop(into)] rowcount: Signal<i32>,
    colcount: i32,
    #[prop(into)] style: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let model = VirtualScrollViewModel::new(total_rows);
    provide_context(model);
    let scroll = move |event: Event| {
        if let Some(grid) = event.current_target().and_then(|target| target.dyn_into::<Element>().ok()) {
            let scroll_top = usize::try_from(grid.scroll_top()).unwrap_or_default();
            let viewport_height = usize::try_from(grid.client_height()).unwrap_or_default();
            model.handle_scroll(scroll_top, viewport_height);
        }
    };

    view! {
        <Grid rowcount=rowcount colcount=colcount style=style class=class on:scroll=scroll>
            {children()}
        </Grid>
    }
}

#[component]
pub fn VirtualizedGridBody(children: Children, #[prop(optional, into)] class: String) -> impl IntoView {
    let model = expect_context::<VirtualScrollViewModel>();
    let class = tw_merge!("grid relative", class);
    let style = move || format!("height: {}px;", model.total_height());

    view! {
        <div role="rowgroup" class=class aria-label="Grid Body" tabindex="0" style=style>
            {children()}
        </div>
    }
}

#[component]
pub fn VirtualFor<T, K, KF, CF, CV>(#[prop(into)] data: Signal<Vec<T>>, key: KF, children: CF) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
    K: Eq + Hash + Clone + Send + 'static,
    KF: Fn(&T) -> K + Clone + Send + Sync + 'static,
    CF: Fn(usize, T) -> CV + Clone + Send + Sync + 'static,
    CV: IntoView + 'static,
{
    let model = expect_context::<VirtualScrollViewModel>();
    let rows = move || {
        let (start, end) = (model.start_index(), model.end_index());
        data.with(|rows| {
            (start..end)
                .filter_map(|index| rows.get(index).map(|row| (index, row.clone())))
                .collect::<Vec<_>>()
        })
    };
    let row_key = move |(index, row): &(usize, T)| (*index, key(row));
    let row = move |(index, row): (usize, T)| children(index, row).into_any();

    view! { <For each=rows key=row_key children=row /> }
}
