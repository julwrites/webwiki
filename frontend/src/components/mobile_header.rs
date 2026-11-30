use crate::components::bottom_bar::SyncStatus;
use crate::components::icons::{
    IconAlertCircle, IconCopy, IconHistory, IconHome, IconMoon, IconMoreHorizontal, IconSettings,
    IconSun,
};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MobileHeaderProps {
    pub volume: String,
    pub path: String,
    pub hidden: bool,
    pub sync_status: SyncStatus,
    pub is_dark: bool,
    pub on_home: Callback<()>,
    pub on_copy_link: Callback<()>,
    pub on_history: Callback<()>,
    pub on_theme_toggle: Callback<()>,
    pub on_settings: Callback<()>,
    pub on_sync_status_click: Callback<()>,
}

pub fn format_page_title(path: &str) -> (String, Option<String>) {
    let trimmed = path.trim_start_matches('/');
    if trimmed.is_empty() {
        return ("Home".to_string(), None);
    }
    let parts: Vec<&str> = trimmed.split('/').collect();
    let filename = parts.last().copied().unwrap_or(trimmed);
    let clean_name = filename
        .strip_suffix(".md")
        .or_else(|| filename.strip_suffix(".markdown"))
        .unwrap_or(filename)
        .replace('_', " ");
    let subtitle = if parts.len() > 1 {
        Some(parts[..parts.len() - 1].join(" / "))
    } else {
        None
    };
    (clean_name, subtitle)
}

#[function_component(MobileHeader)]
pub fn mobile_header(props: &MobileHeaderProps) -> Html {
    let menu_open = use_state(|| false);

    let (title, folder_sub) = format_page_title(&props.path);
    let subtitle = match (&props.volume[..], folder_sub) {
        ("default", sub) => sub,
        (vol, Some(sub)) => Some(format!("{} / {}", vol, sub)),
        (vol, None) => Some(vol.to_string()),
    };

    let pin_visible = matches!(
        props.sync_status,
        SyncStatus::Error(_) | SyncStatus::Conflict(_)
    ) || *menu_open;
    let is_hidden = props.hidden && !pin_visible;

    let toggle_menu = {
        let menu_open = menu_open.clone();
        Callback::from(move |_| menu_open.set(!*menu_open))
    };

    let close_and = |cb: Callback<()>| {
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            menu_open.set(false);
            cb.emit(());
        })
    };

    let sync_pill = match &props.sync_status {
        SyncStatus::Syncing => html! {
            <button
                class="sync-pill sync-pill--syncing"
                type="button"
                onclick={let cb = props.on_sync_status_click.clone(); move |_| cb.emit(())}
                aria-label="Syncing"
                title="Syncing with remote..."
            >
                <span class="sync-dot syncing" />
            </button>
        },
        SyncStatus::Error(msg) => html! {
            <button
                class="sync-pill sync-pill--error"
                type="button"
                onclick={let cb = props.on_sync_status_click.clone(); move |_| cb.emit(())}
                aria-label={format!("Sync error: {}", msg)}
                title={msg.clone()}
            >
                <IconAlertCircle size={14} />
                <span>{ "Sync" }</span>
            </button>
        },
        SyncStatus::Conflict(count) => html! {
            <button
                class="sync-pill sync-pill--conflict"
                type="button"
                onclick={let cb = props.on_sync_status_click.clone(); move |_| cb.emit(())}
                aria-label={format!("{} merge conflicts", count)}
                title="Resolve merge conflicts"
            >
                <IconAlertCircle size={14} />
                <span>{ format!("Conflict ({})", count) }</span>
            </button>
        },
        _ => html! {},
    };

    html! {
        <>
            <header class={classes!("mobile-header", if is_hidden { "mobile-header--hidden" } else { "" })}>
                <div class="mobile-header-title-wrap">
                    <div class="mobile-header-title">{ title }</div>
                    if let Some(sub) = subtitle {
                        <div class="mobile-header-subtitle">{ sub }</div>
                    }
                </div>

                { sync_pill }

                <button
                    class="btn-icon btn-icon-touch"
                    type="button"
                    onclick={toggle_menu}
                    aria-label="More actions"
                    aria-haspopup="menu"
                    aria-expanded={(*menu_open).to_string()}
                >
                    <IconMoreHorizontal size={20} />
                </button>
            </header>

            if *menu_open {
                <div
                    class="fixed inset-0"
                    style="z-index: calc(var(--z-dropdown) - 1);"
                    onclick={let menu_open = menu_open.clone(); move |_| menu_open.set(false)}
                />
                <div
                    class="overflow-menu fixed"
                    style="top: calc(var(--header-height-mobile) + var(--safe-top) + 4px); right: 12px;"
                    role="menu"
                >
                    <button class="overflow-menu-item" type="button" role="menuitem" onclick={close_and(props.on_home.clone())}>
                        <IconHome size={18} />
                        <span>{ "Home" }</span>
                    </button>
                    <button class="overflow-menu-item" type="button" role="menuitem" onclick={close_and(props.on_copy_link.clone())}>
                        <IconCopy size={18} />
                        <span>{ "Copy Wikilink" }</span>
                    </button>
                    <button class="overflow-menu-item" type="button" role="menuitem" onclick={close_and(props.on_history.clone())}>
                        <IconHistory size={18} />
                        <span>{ "Page History" }</span>
                    </button>
                    <div class="overflow-menu-divider" />
                    <button class="overflow-menu-item" type="button" role="menuitem" onclick={close_and(props.on_theme_toggle.clone())}>
                        if props.is_dark {
                            <IconSun size={18} />
                            <span>{ "Light Mode" }</span>
                        } else {
                            <IconMoon size={18} />
                            <span>{ "Dark Mode" }</span>
                        }
                    </button>
                    <button class="overflow-menu-item" type="button" role="menuitem" onclick={close_and(props.on_settings.clone())}>
                        <IconSettings size={18} />
                        <span>{ "Settings" }</span>
                    </button>
                </div>
            }
        </>
    }
}
