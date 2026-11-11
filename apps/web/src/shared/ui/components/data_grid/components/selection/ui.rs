use std::hash::Hash;

use leptos::prelude::*;

use super::DataGridSelectionViewModel;
use crate::shared::ui::{Checkbox, GridSelectHeaderCell};

#[component]
pub fn GridSelectAllCell<Id: Copy + Eq + Hash + Send + Sync + 'static>(selection: DataGridSelectionViewModel<Id>) -> impl IntoView {
    let all_selected = move || selection.all_selected();
    let select_all = Callback::new(move |selected| selection.select_all(selected));

    view! {
        <GridSelectHeaderCell>
            <div class="py-1.5 px-3 size-full">
                <Checkbox checked=Signal::derive(all_selected) on_checked_change=select_all aria_label="Select all" />
            </div>
        </GridSelectHeaderCell>
    }
}
