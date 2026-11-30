use crate::components::icons::{IconEdit, IconMenu, IconPlus, IconSearch};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MobileFloatingBarProps {
    pub is_drawer_open: bool,
    pub can_edit: bool,
    pub can_append: bool,
    pub on_toggle_drawer: Callback<()>,
    pub on_search: Callback<()>,
    pub on_edit: Callback<()>,
    pub on_quick_append: Callback<()>,
}

#[function_component(MobileFloatingBar)]
pub fn mobile_floating_bar(props: &MobileFloatingBarProps) -> Html {
    let on_toggle_drawer = props.on_toggle_drawer.clone();
    let on_search = props.on_search.clone();
    let on_edit = props.on_edit.clone();
    let on_quick_append = props.on_quick_append.clone();

    html! {
        <nav class="mobile-floating-bar" aria-label="Mobile navigation">
            <button
                class={classes!("floating-action-btn", if props.is_drawer_open { "active" } else { "" })}
                type="button"
                onclick={move |_| on_toggle_drawer.emit(())}
                aria-label="Open file drawer"
                aria-expanded={props.is_drawer_open.to_string()}
            >
                <IconMenu size={20} />
            </button>

            <button
                class="floating-search-pill"
                type="button"
                onclick={move |_| on_search.emit(())}
                aria-label="Search notes"
            >
                <IconSearch size={18} />
                <span>{ "Search" }</span>
            </button>

            <button
                class="floating-action-btn"
                type="button"
                disabled={!props.can_edit}
                aria-disabled={(!props.can_edit).to_string()}
                onclick={move |_| on_edit.emit(())}
                aria-label="Edit page"
            >
                <IconEdit size={20} />
            </button>

            <button
                class="floating-action-btn floating-action-btn--primary"
                type="button"
                disabled={!props.can_append}
                aria-disabled={(!props.can_append).to_string()}
                onclick={move |_| on_quick_append.emit(())}
                aria-label="Quick append to page"
            >
                <IconPlus size={20} />
            </button>
        </nav>
    }
}
