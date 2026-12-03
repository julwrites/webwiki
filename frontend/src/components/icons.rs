use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct IconProps {
    #[prop_or_default]
    pub size: Option<u32>,
    #[prop_or_default]
    pub class: Classes,
}

fn size_str(size: Option<u32>, default: u32) -> String {
    size.unwrap_or(default).to_string()
}

#[function_component(IconPlus)]
pub fn icon_plus(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="12" y1="5" x2="12" y2="19"></line>
            <line x1="5" y1="12" x2="19" y2="12"></line>
        </svg>
    }
}

#[function_component(IconHistory)]
pub fn icon_history(props: &IconProps) -> Html {
    let s = size_str(props.size, 24);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" width={s.clone()} height={s} viewBox="0 0 24 24" class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="10"></circle>
            <polyline points="12 6 12 12 16 14"></polyline>
        </svg>
    }
}

#[function_component(IconSettings)]
pub fn icon_settings(props: &IconProps) -> Html {
    let s = size_str(props.size, 24);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" width={s.clone()} height={s} viewBox="0 0 24 24" class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="3"></circle>
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"></path>
        </svg>
    }
}

#[function_component(IconMenu)]
pub fn icon_menu(props: &IconProps) -> Html {
    let s = size_str(props.size, 20);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="3" y1="12" x2="21" y2="12"></line>
            <line x1="3" y1="6" x2="21" y2="6"></line>
            <line x1="3" y1="18" x2="21" y2="18"></line>
        </svg>
    }
}

#[function_component(IconSearch)]
pub fn icon_search(props: &IconProps) -> Html {
    let s = size_str(props.size, 20);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="11" cy="11" r="8"></circle>
            <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
        </svg>
    }
}

#[function_component(IconEdit)]
pub fn icon_edit(props: &IconProps) -> Html {
    let s = size_str(props.size, 20);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"></path>
            <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"></path>
        </svg>
    }
}

#[function_component(IconGitCommit)]
pub fn icon_git_commit(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="4"></circle>
            <line x1="1.05" y1="12" x2="7" y2="12"></line>
            <line x1="17.01" y1="12" x2="22.96" y2="12"></line>
        </svg>
    }
}

#[function_component(IconDownload)] // Pull
pub fn icon_download(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
            <polyline points="7 10 12 15 17 10"></polyline>
            <line x1="12" y1="15" x2="12" y2="3"></line>
        </svg>
    }
}

#[function_component(IconUpload)] // Push
pub fn icon_upload(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
            <polyline points="17 8 12 3 7 8"></polyline>
            <line x1="12" y1="3" x2="12" y2="15"></line>
        </svg>
    }
}

#[function_component(IconSun)]
pub fn icon_sun(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="5"></circle>
            <line x1="12" y1="1" x2="12" y2="3"></line>
            <line x1="12" y1="21" x2="12" y2="23"></line>
            <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"></line>
            <line x1="18.36" y1="18.36" x2="19.78" y2="19.78"></line>
            <line x1="1" y1="12" x2="3" y2="12"></line>
            <line x1="21" y1="12" x2="23" y2="12"></line>
            <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"></line>
            <line x1="18.36" y1="5.64" x2="19.78" y2="4.22"></line>
        </svg>
    }
}

#[function_component(IconMoon)]
pub fn icon_moon(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>
        </svg>
    }
}

#[function_component(IconHome)]
pub fn icon_home(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"></path>
            <polyline points="9 22 9 12 15 12 15 22"></polyline>
        </svg>
    }
}

#[function_component(IconCopy)]
pub fn icon_copy(props: &IconProps) -> Html {
    let s = size_str(props.size, 20);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
        </svg>
    }
}

#[function_component(IconTrash)]
pub fn icon_trash(props: &IconProps) -> Html {
    let s = size_str(props.size, 16);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="3 6 5 6 21 6"></polyline>
            <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"></path>
            <line x1="10" y1="11" x2="10" y2="17"></line>
            <line x1="14" y1="11" x2="14" y2="17"></line>
        </svg>
    }
}

// ==========================================================================
// Phase 0 Design System Icon Additions
// ==========================================================================

#[function_component(IconMoreHorizontal)]
pub fn icon_more_horizontal(props: &IconProps) -> Html {
    let s = size_str(props.size, 20);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="1"></circle>
            <circle cx="19" cy="12" r="1"></circle>
            <circle cx="5" cy="12" r="1"></circle>
        </svg>
    }
}

#[function_component(IconX)]
pub fn icon_x(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="18" y1="6" x2="6" y2="18"></line>
            <line x1="6" y1="6" x2="18" y2="18"></line>
        </svg>
    }
}

#[function_component(IconCheck)]
pub fn icon_check(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="20 6 9 17 4 12"></polyline>
        </svg>
    }
}

#[function_component(IconUndo)]
pub fn icon_undo(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="9 14 4 9 9 4"></polyline>
            <path d="M20 20v-7a4 4 0 0 0-4-4H4"></path>
        </svg>
    }
}

#[function_component(IconRedo)]
pub fn icon_redo(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="15 14 20 9 15 4"></polyline>
            <path d="M4 20v-7a4 4 0 0 1 4-4h12"></path>
        </svg>
    }
}

#[function_component(IconIndent)]
pub fn icon_indent(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="3 8 7 12 3 16"></polyline>
            <line x1="21" y1="12" x2="11" y2="12"></line>
            <line x1="21" y1="6" x2="11" y2="6"></line>
            <line x1="21" y1="18" x2="11" y2="18"></line>
        </svg>
    }
}

#[function_component(IconOutdent)]
pub fn icon_outdent(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="7 8 3 12 7 16"></polyline>
            <line x1="21" y1="12" x2="11" y2="12"></line>
            <line x1="21" y1="6" x2="11" y2="6"></line>
            <line x1="21" y1="18" x2="11" y2="18"></line>
        </svg>
    }
}

#[function_component(IconList)]
pub fn icon_list(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="8" y1="6" x2="21" y2="6"></line>
            <line x1="8" y1="12" x2="21" y2="12"></line>
            <line x1="8" y1="18" x2="21" y2="18"></line>
            <line x1="3" y1="6" x2="3.01" y2="6"></line>
            <line x1="3" y1="12" x2="3.01" y2="12"></line>
            <line x1="3" y1="18" x2="3.01" y2="18"></line>
        </svg>
    }
}

#[function_component(IconChecklist)]
pub fn icon_checklist(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="9 11 12 14 22 4"></polyline>
            <path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"></path>
        </svg>
    }
}

#[function_component(IconCalendar)]
pub fn icon_calendar(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="3" y="4" width="18" height="18" rx="2" ry="2"></rect>
            <line x1="16" y1="2" x2="16" y2="6"></line>
            <line x1="8" y1="2" x2="8" y2="6"></line>
            <line x1="3" y1="10" x2="21" y2="10"></line>
        </svg>
    }
}

#[function_component(IconAlignLeft)]
pub fn icon_align_left(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="17" y1="10" x2="3" y2="10"></line>
            <line x1="21" y1="6" x2="3" y2="6"></line>
            <line x1="21" y1="14" x2="3" y2="14"></line>
            <line x1="17" y1="18" x2="3" y2="18"></line>
        </svg>
    }
}

#[function_component(IconEye)]
pub fn icon_eye(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"></path>
            <circle cx="12" cy="12" r="3"></circle>
        </svg>
    }
}

#[function_component(IconCode)]
pub fn icon_code(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="16 18 22 12 16 6"></polyline>
            <polyline points="8 6 2 12 8 18"></polyline>
        </svg>
    }
}

#[function_component(IconLink)]
pub fn icon_link(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"></path>
            <path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"></path>
        </svg>
    }
}

#[function_component(IconAlertCircle)]
pub fn icon_alert_circle(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="10"></circle>
            <line x1="12" y1="8" x2="12" y2="12"></line>
            <line x1="12" y1="16" x2="12.01" y2="16"></line>
        </svg>
    }
}

#[function_component(IconRefresh)]
pub fn icon_refresh(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <polyline points="23 4 23 10 17 10"></polyline>
            <polyline points="1 20 1 14 7 14"></polyline>
            <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"></path>
        </svg>
    }
}

#[function_component(IconArrowDown)]
pub fn icon_arrow_down(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="12" y1="5" x2="12" y2="19"></line>
            <polyline points="19 12 12 19 5 12"></polyline>
        </svg>
    }
}

#[function_component(IconArrowUp)]
pub fn icon_arrow_up(props: &IconProps) -> Html {
    let s = size_str(props.size, 18);
    html! {
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width={s.clone()} height={s} class={props.class.clone()} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <line x1="12" y1="19" x2="12" y2="5"></line>
            <polyline points="5 12 12 5 19 12"></polyline>
        </svg>
    }
}
