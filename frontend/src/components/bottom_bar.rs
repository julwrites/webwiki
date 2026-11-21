use crate::components::icons::{
    IconCopy, IconHome, IconMenu, IconMoon, IconPlus, IconSearch, IconSettings, IconSun,
};
use yew::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub enum SyncStatus {
    Idle,
    Syncing,
    Synced(String),
    Error(String),
    Conflict(usize),
}

#[derive(Properties, PartialEq)]
pub struct BottomBarProps {
    pub on_toggle_drawer: Callback<()>,
    pub on_search: Callback<()>,
    pub on_edit: Callback<()>,
    pub on_home: Callback<()>,
    pub on_new_file: Callback<()>,
    pub on_theme_toggle: Callback<()>,
    pub on_settings: Callback<()>,
    pub on_history: Callback<()>,
    pub on_copy_link: Callback<()>,
    pub on_sync_status_click: Callback<()>,
    pub sync_status: SyncStatus,
    pub is_dark: bool,
    pub is_drawer_open: bool,
    pub search_shortcut: String,
}

#[function_component(BottomBar)]
pub fn bottom_bar(props: &BottomBarProps) -> Html {
    let on_toggle = props.on_toggle_drawer.clone();
    let on_search = props.on_search.clone();
    let on_home = props.on_home.clone();
    let on_new_file = props.on_new_file.clone();
    let on_theme_toggle = props.on_theme_toggle.clone();
    let on_sync_status_click = props.on_sync_status_click.clone();
    let search_label = format!("Search files ({})", props.search_shortcut);
    let search_text = format!("Search files... ({})", props.search_shortcut);

    let (status_class, status_label, status_title) = match &props.sync_status {
        SyncStatus::Idle => ("idle", "Sync".to_string(), "Auto-sync enabled".to_string()),
        SyncStatus::Syncing => (
            "syncing",
            "Syncing...".to_string(),
            "Syncing with remote...".to_string(),
        ),
        SyncStatus::Synced(msg) => ("synced", "Synced".to_string(), msg.clone()),
        SyncStatus::Error(msg) => (
            "error",
            "Sync Error".to_string(),
            format!("Sync failed: {}", msg),
        ),
        SyncStatus::Conflict(count) => (
            "conflict",
            format!("Conflict ({})", count),
            "Merge conflict detected — click to resolve".to_string(),
        ),
    };

    html! {
        <div class="bottom-bar">
            // Drawer Toggle
            <button
                class={classes!("bottom-bar-btn", if props.is_drawer_open { "active" } else { "" })}
                onclick={move |_| on_toggle.emit(())}
                title="Toggle File Tree" aria-label="Toggle File Tree"
                aria-expanded={props.is_drawer_open.to_string()}
            >
                <IconMenu />
            </button>

            // Home
            <button class="bottom-bar-btn" onclick={move |_| on_home.emit(())} title="Home" aria-label="Home">
                <IconHome />
            </button>

            // Search Trigger (Dominant)
            <button class="bottom-bar-search-trigger" onclick={move |_| on_search.emit(())} aria-label={search_label.clone()} title={search_label}>
                <IconSearch />
                <span>{ search_text }</span>
            </button>

            // New File
            <button class="bottom-bar-btn" onclick={move |_| on_new_file.emit(())} title="New File" aria-label="New File">
                <IconPlus />
            </button>

            // Sync Status Indicator
            <button
                class={classes!("bottom-bar-btn", "sync-status-btn", status_class)}
                onclick={move |_| on_sync_status_click.emit(())}
                title={status_title.clone()}
                aria-label={status_title}
            >
                <span class={classes!("sync-dot", status_class)} />
                <span class="sync-label">{ status_label }</span>
            </button>

            // Copy Link
            <button class="bottom-bar-btn" onclick={let on_copy_link = props.on_copy_link.clone(); move |_| on_copy_link.emit(())} title="Copy Link" aria-label="Copy Link">
                <IconCopy />
            </button>

            // Settings
            <button class="bottom-bar-btn" onclick={let on_settings = props.on_settings.clone(); move |_| on_settings.emit(())} title="Settings" aria-label="Settings">
                <IconSettings />
            </button>

            // Theme Toggle
            <button class="bottom-bar-btn" onclick={move |_| on_theme_toggle.emit(())} title="Toggle Theme" aria-label="Toggle Theme" aria-pressed={props.is_dark.to_string()}>
                if props.is_dark {
                    <IconSun />
                } else {
                    <IconMoon />
                }
            </button>
        </div>
    }
}
