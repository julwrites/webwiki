mod components;
mod hooks;
mod login;
mod parsers;
mod search_bar;

use common::{ConflictFile, SyncRequest, SyncResponse, WikiPage};
use components::bottom_bar::{BottomBar, SyncStatus};
use components::command_palette::{record_recent_note, CommandPalette};
use components::conflict_modal::ConflictModal;
use components::drawer::Drawer;
use components::history_modal::HistoryModal;
use components::icons::{
    IconAlertCircle, IconArrowDown, IconArrowUp, IconCalendar, IconChecklist, IconCode, IconIndent,
    IconLink, IconList, IconOutdent, IconRedo, IconUndo,
};
use components::mobile_floating_bar::MobileFloatingBar;
use components::mobile_header::MobileHeader;
use components::quick_append_sheet::QuickAppendSheet;
use components::reauth_modal::ReauthModal;
use components::settings_modal::SettingsModal;
use components::toast::{ToastKind, ToastMessage, ToastStack, ToastTrigger};
use gloo_net::http::Request;
use gloo_storage::Storage;
use hooks::{use_create_file, use_key_handler, KeyHandlerProps, Shortcuts, SyncTrigger};
use login::Login;
use wasm_bindgen::prelude::*;
use yew::prelude::*;
use yew_router::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn setupEditor(
        element_id: &str,
        initial_content: &str,
        callback: &Closure<dyn FnMut(String)>,
        vim_mode: bool,
        on_quit_callback: &Closure<dyn FnMut()>,
    );
    fn wrapSelection(element_id: &str, prefix: &str, suffix: &str);
    fn insertTextAtCursor(element_id: &str, text: &str);
    fn toggleHeader(element_id: &str, level: i32);
    fn toggleLinePrefix(element_id: &str, prefix: &str);
    fn indentSelection(element_id: &str);
    fn outdentSelection(element_id: &str);
    fn renderMermaid();
    fn renderGraphviz(element_id: &str, content: &str);
    fn renderDrawio(element_id: &str, xml: &str);
    fn triggerSave(element_id: &str);
    fn triggerUndo(element_id: &str);
    fn triggerRedo(element_id: &str);
    fn focusEditor(element_id: &str);
    fn applyEditorShortcuts();
    fn registerOpenSearchCallback(callback: &Closure<dyn FnMut()>);
    fn insertDateTime(element_id: &str);
    fn getEditorContent(element_id: &str) -> String;
    fn onEditorChange(element_id: &str, callback: &Closure<dyn FnMut()>);
    fn destroyEditor(element_id: &str);
}

fn is_ipad_from_signals(user_agent: &str, platform: &str, max_touch_points: i32) -> bool {
    if user_agent.to_lowercase().contains("ipad") {
        return true;
    }
    platform == "MacIntel" && max_touch_points > 1
}

fn is_ipad_device() -> bool {
    let nav = gloo_utils::window().navigator();
    let ua = nav.user_agent().unwrap_or_default();
    let platform = nav.platform().unwrap_or_default();
    let touch_points = nav.max_touch_points();
    is_ipad_from_signals(&ua, &platform, touch_points)
}

fn check_is_mobile_viewport() -> bool {
    if is_ipad_device() {
        return false;
    }
    gloo_utils::window()
        .match_media("(max-width: 768px)")
        .ok()
        .flatten()
        .map(|mql| mql.matches())
        .unwrap_or(false)
}

#[hook]
fn use_is_mobile() -> bool {
    let is_mobile = use_state(check_is_mobile_viewport);
    {
        let is_mobile = is_mobile.clone();
        use_effect_with((), move |_| {
            let window = gloo_utils::window();
            let cb = Closure::wrap(Box::new(move || {
                is_mobile.set(check_is_mobile_viewport());
            }) as Box<dyn FnMut()>);
            let _ = window.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
            move || {
                let _ = window
                    .remove_event_listener_with_callback("resize", cb.as_ref().unchecked_ref());
                drop(cb);
            }
        });
    }
    *is_mobile
}

fn is_touch_or_mobile_from_signals(
    is_mobile_viewport: bool,
    pointer_coarse: bool,
    user_agent: &str,
    platform: &str,
    max_touch_points: i32,
) -> bool {
    if is_ipad_from_signals(user_agent, platform, max_touch_points) {
        return false;
    }
    if is_mobile_viewport || pointer_coarse || max_touch_points > 1 {
        return true;
    }
    let lower = user_agent.to_lowercase();
    lower.contains("mobile") || lower.contains("android")
}

fn is_touch_or_mobile_device() -> bool {
    let window = gloo_utils::window();
    let is_mobile_viewport = check_is_mobile_viewport();
    let pointer_coarse = window
        .match_media("(pointer: coarse)")
        .ok()
        .flatten()
        .map(|mql| mql.matches())
        .unwrap_or(false);
    let nav = window.navigator();
    let ua = nav.user_agent().unwrap_or_default();
    let platform = nav.platform().unwrap_or_default();
    let touch_points = nav.max_touch_points();
    is_touch_or_mobile_from_signals(
        is_mobile_viewport,
        pointer_coarse,
        &ua,
        &platform,
        touch_points,
    )
}

#[derive(Clone, PartialEq, Default)]
struct ActivePageMeta {
    can_edit: bool,
    can_append: bool,
    content: String,
}

#[derive(Clone, Routable, PartialEq)]
pub(crate) enum Route {
    #[at("/wiki/:volume/*path")]
    Wiki { volume: String, path: String },
    #[at("/login")]
    Login,
    #[at("/")]
    Home,
    #[not_found]
    #[at("/404")]
    NotFound,
}

#[function_component(App)]
pub fn app() -> Html {
    html! {
        <BrowserRouter>
            <Layout />
        </BrowserRouter>
    }
}

async fn perform_git_sync(
    volume: String,
    endpoint: &'static str,
    message: Option<String>,
    sync_status: UseStateHandle<SyncStatus>,
    conflict_state: UseStateHandle<Option<(String, Vec<ConflictFile>)>>,
    show_conflict_modal: UseStateHandle<bool>,
) {
    let current_path = gloo_utils::window()
        .location()
        .pathname()
        .unwrap_or_default();
    if current_path == "/login" {
        return;
    }

    sync_status.set(SyncStatus::Syncing);
    let url = format!("/api/git/{}/{}", volume, endpoint);
    let req = if endpoint == "sync" {
        let author_name = gloo_storage::LocalStorage::get::<String>("author_name").ok();
        let author_email = gloo_storage::LocalStorage::get::<String>("author_email").ok();
        let payload = SyncRequest {
            author_name,
            author_email,
            message,
        };
        match Request::post(&url).json(&payload) {
            Ok(r) => r,
            Err(e) => {
                sync_status.set(SyncStatus::Error(format!("Request error: {}", e)));
                return;
            }
        }
    } else {
        match Request::post(&url).build() {
            Ok(r) => r,
            Err(e) => {
                sync_status.set(SyncStatus::Error(format!("Request error: {}", e)));
                return;
            }
        }
    };

    match req.send().await {
        Ok(r) if r.status() == 401 => {
            let _ = gloo_utils::window().location().set_href("/login");
        }
        Ok(r) if r.status() == 409 => {
            if let Ok(resp) = r.json::<SyncResponse>().await {
                let count = resp.conflicts.len();
                conflict_state.set(Some((resp.message, resp.conflicts)));
                show_conflict_modal.set(true);
                sync_status.set(SyncStatus::Conflict(count));
            } else {
                sync_status.set(SyncStatus::Error("Merge conflict detected".to_string()));
            }
        }
        Ok(r) if r.ok() => {
            let msg = r
                .json::<SyncResponse>()
                .await
                .map(|s| s.message)
                .unwrap_or_else(|_| "Synced".to_string());
            sync_status.set(SyncStatus::Synced(msg));
        }
        Ok(r) => {
            let err_msg = match r.json::<SyncResponse>().await {
                Ok(s) => s.message,
                Err(_) => r
                    .text()
                    .await
                    .unwrap_or_else(|_| format!("HTTP {}", r.status())),
            };
            sync_status.set(SyncStatus::Error(err_msg));
        }
        Err(e) => {
            sync_status.set(SyncStatus::Error(format!("Network error: {}", e)));
        }
    }
}

#[function_component(Layout)]
fn layout() -> Html {
    let route = use_route::<Route>();
    let navigator = use_navigator();
    let is_mobile = use_is_mobile();
    let is_login_route = matches!(route, Some(Route::Login));

    let current_volume = match route.clone() {
        Some(Route::Wiki { volume, .. }) => volume,
        _ => "default".to_string(),
    };
    let current_path = match route.clone() {
        Some(Route::Wiki { path, .. }) => path,
        Some(Route::Home) => "index.md".to_string(),
        _ => String::new(),
    };

    let show_settings_modal = use_state(|| false);
    let show_history_modal = use_state(|| false);
    let show_conflict_modal = use_state(|| false);
    let show_reauth_modal = use_state(|| false);
    let reauth_retry_nonce = use_state(|| 0u32);
    let is_drawer_open = use_state(|| false);
    let is_search_open = use_state(|| false);
    let is_quick_append_open = use_state(|| false);
    let is_editing = use_state(|| false);
    let header_hidden = use_state(|| false);
    let is_scrollable = use_state(|| false);
    let is_near_bottom = use_state(|| false);
    let last_scroll_top = use_mut_ref(|| 0i32);
    let content_ref = use_node_ref();
    let active_page_meta = use_state(ActivePageMeta::default);
    let external_page_update = use_state(|| Option::<WikiPage>::None);
    let shortcuts = use_state(Shortcuts::load);
    let open_search_closure_ref = use_mut_ref(|| Option::<Closure<dyn FnMut()>>::None);

    let sync_status = use_state(|| SyncStatus::Idle);
    let conflict_state = use_state(|| Option::<(String, Vec<ConflictFile>)>::None);

    // Non-blocking Toast queue
    let toasts = use_state(Vec::<ToastMessage>::new);
    let next_toast_id = use_mut_ref(|| 1u32);
    let push_toast = {
        let toasts = toasts.clone();
        let next_toast_id = next_toast_id.clone();
        Callback::from(move |(text, kind): (String, ToastKind)| {
            let id = {
                let mut guard = next_toast_id.borrow_mut();
                let current = *guard;
                *guard = current.wrapping_add(1);
                current
            };
            let mut list = (*toasts).clone();
            list.push(ToastMessage { id, text, kind });
            if list.len() > 3 {
                list.remove(0);
            }
            toasts.set(list);

            let toasts_after = toasts.clone();
            let timeout = gloo_timers::callback::Timeout::new(3000, move || {
                let filtered: Vec<_> = (*toasts_after)
                    .iter()
                    .filter(|t| t.id != id)
                    .cloned()
                    .collect();
                toasts_after.set(filtered);
            });
            timeout.forget();
        })
    };

    // Register global JS callback so Vim Normal mode <Ctrl+p><Ctrl+f> can open the Command Palette
    {
        let is_search_open = is_search_open.clone();
        let open_search_closure_ref = open_search_closure_ref.clone();
        use_effect_with((), move |_| {
            let cb = Closure::wrap(Box::new(move || {
                is_search_open.set(true);
            }) as Box<dyn FnMut()>);
            registerOpenSearchCallback(&cb);
            *open_search_closure_ref.borrow_mut() = Some(cb);
            move || {
                *open_search_closure_ref.borrow_mut() = None;
            }
        });
    }

    // Reset editing/header state and record Recent Note on volume OR path change
    {
        let is_editing = is_editing.clone();
        let header_hidden = header_hidden.clone();
        let is_quick_append_open = is_quick_append_open.clone();
        let external_page_update = external_page_update.clone();
        use_effect_with(
            (current_volume.clone(), current_path.clone()),
            move |(vol, path)| {
                is_editing.set(false);
                header_hidden.set(false);
                is_quick_append_open.set(false);
                external_page_update.set(None);
                if !path.is_empty() {
                    record_recent_note(vol, path);
                }
                || ()
            },
        );
    }

    let vim_mode = use_state(|| {
        if let Ok(stored) = gloo_storage::LocalStorage::get("vim_mode") {
            return stored;
        }
        !is_touch_or_mobile_device()
    });

    // Theme state
    let theme = use_state(|| {
        let storage = gloo_storage::LocalStorage::get("theme");
        storage.unwrap_or_else(|_| "dark".to_string())
    });

    {
        let theme = theme.clone();
        use_effect_with((*theme).clone(), move |theme_val| {
            let _ = gloo_utils::document()
                .document_element()
                .map(|el| el.set_attribute("data-theme", theme_val));
            || ()
        });
    }

    // Pull latest from remote every time the user connects / switches volume
    {
        let volume = current_volume.clone();
        let sync_status = sync_status.clone();
        let conflict_state = conflict_state.clone();
        let show_conflict_modal = show_conflict_modal.clone();
        use_effect_with(volume, move |volume| {
            let volume = volume.clone();
            let sync_status = sync_status.clone();
            let conflict_state = conflict_state.clone();
            let show_conflict_modal = show_conflict_modal.clone();

            wasm_bindgen_futures::spawn_local(async move {
                perform_git_sync(
                    volume,
                    "pull",
                    None,
                    sync_status,
                    conflict_state,
                    show_conflict_modal,
                )
                .await;
            });
            || ()
        });
    }

    // Sync on session loss (pagehide / tab close)
    {
        let volume = current_volume.clone();
        use_effect_with(volume, move |volume| {
            let volume = volume.clone();
            let window = gloo_utils::window();
            let cb = Closure::wrap(Box::new(move |_e: web_sys::Event| {
                let current_path = gloo_utils::window()
                    .location()
                    .pathname()
                    .unwrap_or_default();
                if current_path != "/login" {
                    let url = format!("/api/git/{}/sync", volume);
                    let _ = gloo_utils::window()
                        .navigator()
                        .send_beacon_with_opt_str(&url, Some("{}"));
                }
            }) as Box<dyn FnMut(web_sys::Event)>);
            let _ =
                window.add_event_listener_with_callback("pagehide", cb.as_ref().unchecked_ref());
            move || {
                let _ = window
                    .remove_event_listener_with_callback("pagehide", cb.as_ref().unchecked_ref());
                drop(cb);
            }
        });
    }

    let trigger_sync = {
        let volume = current_volume.clone();
        let sync_status = sync_status.clone();
        let conflict_state = conflict_state.clone();
        let show_conflict_modal = show_conflict_modal.clone();
        Callback::from(move |message: Option<String>| {
            let volume = volume.clone();
            let sync_status = sync_status.clone();
            let conflict_state = conflict_state.clone();
            let show_conflict_modal = show_conflict_modal.clone();
            wasm_bindgen_futures::spawn_local(async move {
                perform_git_sync(
                    volume,
                    "sync",
                    message,
                    sync_status,
                    conflict_state,
                    show_conflict_modal,
                )
                .await;
            });
        })
    };

    let toggle_theme = {
        let theme = theme.clone();
        Callback::from(move |_| {
            let new_theme = if *theme == "dark" { "light" } else { "dark" };
            let _ = gloo_storage::LocalStorage::set("theme", new_theme);
            theme.set(new_theme.to_string());
        })
    };

    let on_toggle_settings = {
        let show_settings_modal = show_settings_modal.clone();
        Callback::from(move |_| show_settings_modal.set(!*show_settings_modal))
    };

    let on_close_settings = {
        let show_settings_modal = show_settings_modal.clone();
        let is_editing = is_editing.clone();
        Callback::from(move |_| {
            show_settings_modal.set(false);
            if *is_editing {
                let timeout = gloo_timers::callback::Timeout::new(20, move || {
                    focusEditor("code-editor");
                });
                timeout.forget();
            }
        })
    };

    let on_save_shortcuts = {
        let shortcuts = shortcuts.clone();
        Callback::from(move |new_shortcuts: Shortcuts| {
            shortcuts.set(new_shortcuts);
            applyEditorShortcuts();
        })
    };

    let on_toggle_history = {
        let show_history_modal = show_history_modal.clone();
        Callback::from(move |_| show_history_modal.set(!*show_history_modal))
    };
    let on_close_history = {
        let show_history_modal = show_history_modal.clone();
        let is_editing = is_editing.clone();
        Callback::from(move |_| {
            show_history_modal.set(false);
            if *is_editing {
                let timeout = gloo_timers::callback::Timeout::new(20, move || {
                    focusEditor("code-editor");
                });
                timeout.forget();
            }
        })
    };

    let on_copy_link = {
        let current_path = current_path.clone();
        let push_toast = push_toast.clone();
        Callback::from(move |_| {
            if !current_path.is_empty() {
                let link = format!("[[{}]]", current_path);
                let clipboard = gloo_utils::window().navigator().clipboard();
                let promise = clipboard.write_text(&link);
                let push_toast = push_toast.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    if let Err(e) = wasm_bindgen_futures::JsFuture::from(promise).await {
                        web_sys::console::error_1(&e);
                        push_toast.emit((
                            "Failed to copy link to clipboard".to_string(),
                            ToastKind::Error,
                        ));
                    } else {
                        push_toast.emit((format!("Copied {}", link), ToastKind::Success));
                    }
                });
            }
        })
    };

    // Actions
    let on_toggle_drawer = {
        let is_drawer_open = is_drawer_open.clone();
        Callback::from(move |_| is_drawer_open.set(!*is_drawer_open))
    };

    let on_search_trigger = {
        let is_search_open = is_search_open.clone();
        Callback::from(move |_| is_search_open.set(true))
    };

    let on_edit_trigger = {
        let is_editing = is_editing.clone();
        Callback::from(move |_| is_editing.set(true))
    };

    let on_save_trigger = Callback::from(move |_| triggerSave("code-editor"));

    let on_edit_toggle = {
        let is_editing = is_editing.clone();
        Callback::from(move |val: bool| is_editing.set(val))
    };

    let on_sync_status_click = {
        let sync_status = sync_status.clone();
        let show_conflict_modal = show_conflict_modal.clone();
        let trigger_sync = trigger_sync.clone();
        Callback::from(move |_| match &*sync_status {
            SyncStatus::Conflict(_) => show_conflict_modal.set(true),
            SyncStatus::Error(msg) => {
                if gloo_dialogs::confirm(&format!("Sync error: {}\n\nRetry sync now?", msg)) {
                    trigger_sync.emit(None);
                }
            }
            _ => trigger_sync.emit(None),
        })
    };

    let on_conflict_resolved = {
        let show_conflict_modal = show_conflict_modal.clone();
        let conflict_state = conflict_state.clone();
        let sync_status = sync_status.clone();
        let navigator = navigator.clone();
        let volume = current_volume.clone();
        let is_editing = is_editing.clone();
        Callback::from(move |resolved_files: Vec<WikiPage>| {
            show_conflict_modal.set(false);
            conflict_state.set(None);
            sync_status.set(SyncStatus::Synced("Conflicts resolved".to_string()));
            if let Some(first) = resolved_files.first() {
                if let Some(nav) = &navigator {
                    nav.push(&Route::Wiki {
                        volume: volume.clone(),
                        path: first.path.clone(),
                    });
                }
                is_editing.set(true);
            }
        })
    };

    let on_home_click = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            if let Some(nav) = &navigator {
                nav.push(&Route::Home);
            }
        })
    };

    let on_new_file_click = use_create_file(current_volume.clone());

    // Key Handler
    use_key_handler(KeyHandlerProps {
        shortcuts: (*shortcuts).clone(),
        on_search: {
            let is_search_open = is_search_open.clone();
            Callback::from(move |_| is_search_open.set(true))
        },
        on_edit: on_edit_trigger.clone(),
        on_save: {
            let on_save_trigger = on_save_trigger.clone();
            let is_editing = is_editing.clone();
            Callback::from(move |_| {
                if *is_editing {
                    on_save_trigger.emit(());
                }
            })
        },
        on_cancel: {
            let is_editing = is_editing.clone();
            Callback::from(move |_| {
                if *is_editing {
                    is_editing.set(false);
                }
            })
        },
        on_toggle_drawer: on_toggle_drawer.clone(),
        on_copy_link: on_copy_link.clone(),
    });

    let is_dark = *theme == "dark";
    let effective_vim_mode = if is_mobile { false } else { *vim_mode };

    // Re-measure whether the current document is scrollable after render/navigation/edit
    {
        let content_ref = content_ref.clone();
        let is_scrollable = is_scrollable.clone();
        let is_near_bottom = is_near_bottom.clone();
        use_effect_with(
            (
                current_volume.clone(),
                current_path.clone(),
                active_page_meta.content.len(),
                *is_editing,
                is_mobile,
            ),
            move |(_, _, _, editing, mobile)| {
                if !*mobile || *editing {
                    is_scrollable.set(false);
                    is_near_bottom.set(false);
                } else {
                    let content_ref = content_ref.clone();
                    let is_scrollable = is_scrollable.clone();
                    let is_near_bottom = is_near_bottom.clone();
                    let timeout = gloo_timers::callback::Timeout::new(120, move || {
                        if let Some(el) = content_ref.cast::<web_sys::Element>() {
                            let scrollable = el.scroll_height() > el.client_height() + 120;
                            let near_bottom =
                                el.scroll_top() + el.client_height() >= el.scroll_height() - 64;
                            is_scrollable.set(scrollable);
                            is_near_bottom.set(near_bottom);
                        }
                    });
                    timeout.forget();
                }
                || ()
            },
        );
    }

    let on_content_scroll = {
        let header_hidden = header_hidden.clone();
        let is_scrollable = is_scrollable.clone();
        let is_near_bottom = is_near_bottom.clone();
        let last_scroll_top = last_scroll_top.clone();
        let content_ref = content_ref.clone();
        let is_editing_val = *is_editing;
        Callback::from(move |_: Event| {
            if !is_mobile || is_editing_val {
                return;
            }
            if let Some(el) = content_ref.cast::<web_sys::Element>() {
                let current = el.scroll_top();
                let scrollable = el.scroll_height() > el.client_height() + 120;
                let near_bottom = current + el.client_height() >= el.scroll_height() - 64;
                if *is_scrollable != scrollable {
                    is_scrollable.set(scrollable);
                }
                if *is_near_bottom != near_bottom {
                    is_near_bottom.set(near_bottom);
                }

                let mut prev = last_scroll_top.borrow_mut();
                let delta = current - *prev;
                if current <= 16 || delta <= -12 {
                    header_hidden.set(false);
                    *prev = current;
                } else if current > 64 && delta >= 24 {
                    header_hidden.set(true);
                    *prev = current;
                }
            }
        })
    };

    let on_scroll_jump = {
        let content_ref = content_ref.clone();
        let is_near_bottom = is_near_bottom.clone();
        let header_hidden = header_hidden.clone();
        Callback::from(move |_: MouseEvent| {
            if let Some(el) = content_ref.cast::<web_sys::Element>() {
                if *is_near_bottom {
                    el.set_scroll_top(0);
                    header_hidden.set(false);
                } else {
                    el.set_scroll_top(el.scroll_height());
                }
            }
        })
    };

    let on_require_reauth = {
        let show_reauth_modal = show_reauth_modal.clone();
        Callback::from(move |_| show_reauth_modal.set(true))
    };

    let on_reauthenticated = {
        let show_reauth_modal = show_reauth_modal.clone();
        let reauth_retry_nonce = reauth_retry_nonce.clone();
        Callback::from(move |_| {
            show_reauth_modal.set(false);
            reauth_retry_nonce.set(*reauth_retry_nonce + 1);
        })
    };

    let on_appended = {
        let external_page_update = external_page_update.clone();
        let content_ref = content_ref.clone();
        Callback::from(move |updated_page: WikiPage| {
            external_page_update.set(Some(updated_page));
            let content_ref = content_ref.clone();
            let timeout = gloo_timers::callback::Timeout::new(120, move || {
                if let Some(el) = content_ref.cast::<web_sys::Element>() {
                    el.set_scroll_top(el.scroll_height());
                }
            });
            timeout.forget();
        })
    };

    let on_page_meta_change = {
        let active_page_meta = active_page_meta.clone();
        Callback::from(move |meta: ActivePageMeta| {
            if *active_page_meta != meta {
                active_page_meta.set(meta);
            }
        })
    };

    let main_class = classes!(
        "content",
        if is_mobile && !is_login_route {
            if *is_editing {
                "mobile-editing-content"
            } else {
                "mobile-reading-content"
            }
        } else {
            ""
        }
    );

    html! {
        <ContextProvider<SyncTrigger> context={SyncTrigger(trigger_sync.clone())}>
        <ContextProvider<ToastTrigger> context={ToastTrigger(push_toast.clone())}>
        <div class="container">
            <Drawer
                is_open={*is_drawer_open}
                on_close={let is_drawer_open = is_drawer_open.clone(); move |_| is_drawer_open.set(false)}
                on_search={let is_search_open = is_search_open.clone(); move |_| is_search_open.set(true)}
            />

            if is_mobile && !is_login_route && !*is_editing {
                <MobileHeader
                    volume={current_volume.clone()}
                    path={current_path.clone()}
                    hidden={*header_hidden}
                    sync_status={(*sync_status).clone()}
                    is_dark={is_dark}
                    on_home={on_home_click.clone()}
                    on_copy_link={on_copy_link.clone()}
                    on_history={on_toggle_history.clone()}
                    on_theme_toggle={toggle_theme.clone()}
                    on_settings={on_toggle_settings.clone()}
                    on_sync_status_click={on_sync_status_click.clone()}
                />
            }

            <main class={main_class} ref={content_ref} onscroll={on_content_scroll}>
                <Switch<Route> render={
                    let is_editing_val = *is_editing;
                    let on_edit_toggle = on_edit_toggle.clone();
                    let on_require_reauth = on_require_reauth.clone();
                    let on_page_meta_change = on_page_meta_change.clone();
                    let external_page = (*external_page_update).clone();
                    let retry_nonce = *reauth_retry_nonce;
                    move |routes| {
                        switch(
                            routes,
                            effective_vim_mode,
                            is_mobile,
                            is_editing_val,
                            on_edit_toggle.clone(),
                            on_require_reauth.clone(),
                            on_page_meta_change.clone(),
                            external_page.clone(),
                            retry_nonce,
                        )
                    }
                } />
            </main>

            if is_mobile {
                if !is_login_route && !*is_editing {
                    if *is_scrollable && !*is_quick_append_open && !*is_search_open && !*is_drawer_open {
                        <button
                            class="mobile-scroll-jump-btn"
                            type="button"
                            onclick={on_scroll_jump}
                            aria-label={if *is_near_bottom { "Scroll to top" } else { "Scroll to bottom" }}
                            title={if *is_near_bottom { "Scroll to top" } else { "Scroll to bottom" }}
                        >
                            if *is_near_bottom {
                                <IconArrowUp size={18} />
                            } else {
                                <IconArrowDown size={18} />
                            }
                        </button>
                    }
                    <MobileFloatingBar
                        is_drawer_open={*is_drawer_open}
                        can_edit={active_page_meta.can_edit}
                        can_append={active_page_meta.can_append}
                        on_toggle_drawer={on_toggle_drawer.clone()}
                        on_search={on_search_trigger.clone()}
                        on_edit={on_edit_trigger.clone()}
                        on_quick_append={let is_quick_append_open = is_quick_append_open.clone(); Callback::from(move |_| is_quick_append_open.set(true))}
                    />
                }
            } else {
                <BottomBar
                    on_toggle_drawer={on_toggle_drawer}
                    on_search={on_search_trigger}
                    on_edit={on_edit_trigger.clone()}
                    on_home={on_home_click}
                    on_new_file={on_new_file_click}
                    on_theme_toggle={toggle_theme.clone()}
                    is_dark={is_dark}
                    is_drawer_open={*is_drawer_open}
                    on_settings={on_toggle_settings.clone()}
                    on_history={on_toggle_history.clone()}
                    on_copy_link={on_copy_link.clone()}
                    on_sync_status_click={on_sync_status_click}
                    sync_status={(*sync_status).clone()}
                    search_shortcut={shortcuts.search.clone()}
                />
            }

            <QuickAppendSheet
                is_open={*is_quick_append_open}
                volume={current_volume.clone()}
                path={current_path.clone()}
                current_content={active_page_meta.content.clone()}
                on_close={let is_quick_append_open = is_quick_append_open.clone(); Callback::from(move |_| is_quick_append_open.set(false))}
                on_appended={on_appended}
                on_require_reauth={on_require_reauth.clone()}
                retry_nonce={*reauth_retry_nonce}
            />

            <CommandPalette
                is_open={*is_search_open}
                on_close={{
                    let is_search_open = is_search_open.clone();
                    let is_editing = is_editing.clone();
                    Callback::from(move |_| {
                        is_search_open.set(false);
                        if *is_editing {
                            let timeout = gloo_timers::callback::Timeout::new(20, move || {
                                focusEditor("code-editor");
                            });
                            timeout.forget();
                        }
                    })
                }}
                on_theme_toggle={toggle_theme.clone()}
                on_settings={on_toggle_settings.clone()}
                on_history={on_toggle_history.clone()}
                on_edit={on_edit_trigger.clone()}
                on_save={on_save_trigger.clone()}
                on_copy_link={on_copy_link.clone()}
                current_volume={current_volume.clone()}
                current_path={current_path.clone()}
                shortcuts={(*shortcuts).clone()}
                is_mobile={is_mobile}
            />

            <HistoryModal
                is_open={*show_history_modal}
                on_close={on_close_history.clone()}
                volume={current_volume.clone()}
                path={current_path.clone()}
            />

            if *show_conflict_modal {
                if let Some((msg, conflicts)) = &*conflict_state {
                    <ConflictModal
                        volume={current_volume.clone()}
                        message={msg.clone()}
                        conflicts={conflicts.clone()}
                        on_close={let show_conflict_modal = show_conflict_modal.clone(); move |_| show_conflict_modal.set(false)}
                        on_resolved={on_conflict_resolved}
                    />
                }
            }

            if *show_settings_modal {
                <SettingsModal on_close={on_close_settings} on_save_shortcuts={on_save_shortcuts} />
            }

            <ReauthModal
                is_open={*show_reauth_modal}
                on_close={let show_reauth_modal = show_reauth_modal.clone(); Callback::from(move |_| show_reauth_modal.set(false))}
                on_authenticated={on_reauthenticated}
            />

            <ToastStack toasts={(*toasts).clone()} />
        </div>
        </ContextProvider<ToastTrigger>>
        </ContextProvider<SyncTrigger>>
    }
}

// Switch function
#[allow(clippy::too_many_arguments)]
fn switch(
    routes: Route,
    vim_mode: bool,
    is_mobile: bool,
    is_editing: bool,
    on_edit_toggle: Callback<bool>,
    on_require_reauth: Callback<()>,
    on_page_meta_change: Callback<ActivePageMeta>,
    external_page: Option<WikiPage>,
    reauth_retry_nonce: u32,
) -> Html {
    match routes {
        Route::Login => html! { <Login /> },
        Route::Wiki { volume, path } => {
            html! { <WikiViewer
                volume={volume}
                path={path}
                vim_mode={vim_mode}
                is_mobile={is_mobile}
                is_editing={is_editing}
                on_edit_toggle={on_edit_toggle}
                on_require_reauth={on_require_reauth}
                on_page_meta_change={on_page_meta_change}
                external_page={external_page}
                reauth_retry_nonce={reauth_retry_nonce}
            /> }
        }
        Route::Home => {
            html! { <WikiViewer
                volume={"default".to_string()}
                path={"index.md".to_string()}
                vim_mode={vim_mode}
                is_mobile={is_mobile}
                is_editing={is_editing}
                on_edit_toggle={on_edit_toggle}
                on_require_reauth={on_require_reauth}
                on_page_meta_change={on_page_meta_change}
                external_page={external_page}
                reauth_retry_nonce={reauth_retry_nonce}
            /> }
        }
        Route::NotFound => html! { <h1>{ "404 Not Found" }</h1> },
    }
}

#[wasm_bindgen(start)]
pub fn run_app() {
    yew::Renderer::<App>::new().render();
}

#[derive(Properties, PartialEq, Clone)]
struct WikiViewerProps {
    volume: String,
    path: String,
    vim_mode: bool,
    is_mobile: bool,
    is_editing: bool,
    on_edit_toggle: Callback<bool>,
    on_require_reauth: Callback<()>,
    on_page_meta_change: Callback<ActivePageMeta>,
    external_page: Option<WikiPage>,
    reauth_retry_nonce: u32,
}

#[derive(PartialEq, Clone)]
enum ViewMode {
    Loading,
    Page(WikiPage),
    Image(String),
    Pdf(String),
    Error(String),
    NotFound(String),
}

fn is_markdown_path(path: &str) -> bool {
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    ext.is_empty() || ext == "md" || ext == "markdown"
}

fn edit_draft_key(volume: &str, path: &str) -> String {
    format!("webwiki_edit_draft:{}:{}", volume, path)
}

#[function_component(WikiViewer)]
fn wiki_viewer(props: &WikiViewerProps) -> Html {
    let view_mode = use_state(|| ViewMode::Loading);
    let sync_trigger = use_context::<SyncTrigger>();
    let toast_trigger = use_context::<ToastTrigger>();

    let is_editing = props.is_editing;
    let is_mobile = props.is_mobile;
    let on_edit_toggle = props.on_edit_toggle.clone();
    let on_require_reauth = props.on_require_reauth.clone();

    let markdown_ref = use_node_ref();
    let save_error = use_state(|| Option::<String>::None);
    let is_saving = use_state(|| false);
    let pending_save_content = use_mut_ref(|| Option::<String>::None);

    // Serialized checkbox PUT queue + 2.5s debounced git sync
    let checkbox_in_flight = use_mut_ref(|| false);
    let checkbox_queued_content = use_mut_ref(|| Option::<String>::None);
    let checkbox_sync_timer = use_mut_ref(|| Option::<gloo_timers::callback::Timeout>::None);

    let path = props.path.clone();
    let volume = props.volume.clone();
    let vim_mode = props.vim_mode;

    // Apply external updates (e.g. from QuickAppendSheet)
    {
        let view_mode = view_mode.clone();
        let current_path = path.clone();
        use_effect_with(props.external_page.clone(), move |ext_page| {
            if let Some(page) = ext_page {
                if page.path == current_path {
                    view_mode.set(ViewMode::Page(page.clone()));
                }
            }
            || ()
        });
    }

    // Report ActivePageMeta to Layout for MobileFloatingBar & QuickAppendSheet
    {
        let on_page_meta_change = props.on_page_meta_change.clone();
        let path_clone = path.clone();
        use_effect_with((*view_mode).clone(), move |vm| {
            let meta = match vm {
                ViewMode::Page(page) => ActivePageMeta {
                    can_edit: true,
                    can_append: is_markdown_path(&page.path),
                    content: page.content.clone(),
                },
                ViewMode::NotFound(_) => ActivePageMeta {
                    can_edit: true,
                    can_append: is_markdown_path(&path_clone),
                    content: String::new(),
                },
                _ => ActivePageMeta::default(),
            };
            on_page_meta_change.emit(meta);
            || ()
        });
    }

    {
        let view_mode = view_mode.clone();
        let save_error = save_error.clone();
        let path = path.clone();
        let volume = volume.clone();
        use_effect_with((volume.clone(), path.clone()), move |_| {
            view_mode.set(ViewMode::Loading);
            save_error.set(None);
            let view_mode = view_mode.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("/api/wiki/{}/{}", volume, path);
                let resp = Request::get(&url).send().await;

                match resp {
                    Ok(r) if r.status() == 401 => {
                        let current_path = gloo_utils::window()
                            .location()
                            .pathname()
                            .unwrap_or_default();
                        if current_path != "/login" {
                            let _ = gloo_utils::window().location().set_href("/login");
                        }
                        view_mode.set(ViewMode::Error("Unauthorized".to_string()));
                    }
                    Ok(r) if r.ok() => {
                        let content_type = r.headers().get("Content-Type").unwrap_or_default();
                        if content_type.contains("application/json") {
                            let page: WikiPage = r.json().await.unwrap_or_else(|_| WikiPage {
                                path: path.clone(),
                                content: "Error parsing JSON".to_string(),
                            });
                            view_mode.set(ViewMode::Page(page));
                        } else if content_type.starts_with("image/") {
                            view_mode.set(ViewMode::Image(url));
                        } else if content_type == "application/pdf" {
                            view_mode.set(ViewMode::Pdf(url));
                        } else {
                            view_mode.set(ViewMode::Error(format!(
                                "Unsupported file type: {}",
                                content_type
                            )));
                        }
                    }
                    _ => view_mode.set(ViewMode::NotFound(path.clone())),
                }
            });
            || ()
        });
    }

    // Effect to trigger diagram rendering when content changes or editing ends
    {
        let view_mode = view_mode.clone();
        use_effect_with(
            (view_mode.clone(), is_editing),
            move |(view_mode, is_editing)| {
                if !*is_editing {
                    if let ViewMode::Page(page) = &**view_mode {
                        let ext = std::path::Path::new(&page.path)
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("")
                            .to_lowercase();

                        match ext.as_str() {
                            "mermaid" | "mmd" => renderMermaid(),
                            "dot" => renderGraphviz("graphviz-container", &page.content),
                            "drawio" | "dio" => renderDrawio("drawio-container", &page.content),
                            _ => {}
                        }
                    }
                }
                || ()
            },
        );
    }

    let on_edit_click = {
        let on_edit_toggle = on_edit_toggle.clone();
        Callback::from(move |_| on_edit_toggle.emit(true))
    };

    let on_rename_click = {
        let cb = hooks::use_rename_file(volume.clone(), path.clone());
        Callback::from(move |_| cb.emit(()))
    };
    let on_delete_click = {
        let cb = hooks::use_delete_file(volume.clone(), path.clone());
        Callback::from(move |_| cb.emit(()))
    };

    // Render sanitized HTML with byte-offset interactive checkboxes
    {
        let volume = volume.clone();
        let path = path.clone();
        let view_mode_clone = view_mode.clone();
        let markdown_ref_clone = markdown_ref.clone();

        use_effect_with((view_mode_clone, is_editing), move |(vm, is_editing)| {
            if !*is_editing {
                if let ViewMode::Page(page) = &**vm {
                    if is_markdown_path(&page.path) {
                        if let Some(div) = markdown_ref_clone.cast::<web_sys::HtmlElement>() {
                            let html_output =
                                parsers::render_markdown_html(&page.content, &volume, &path, true);
                            div.set_inner_html(&html_output);
                        }
                    }
                }
            }
            || ()
        });
    }

    // Interactive checkbox click/change handler (delegated on markdown container)
    let on_markdown_change = {
        let view_mode = view_mode.clone();
        let volume = volume.clone();
        let path = path.clone();
        let sync_trigger = sync_trigger.clone();
        let toast_trigger = toast_trigger.clone();
        let on_require_reauth = on_require_reauth.clone();
        let checkbox_in_flight = checkbox_in_flight.clone();
        let checkbox_queued_content = checkbox_queued_content.clone();
        let checkbox_sync_timer = checkbox_sync_timer.clone();

        Callback::from(move |e: Event| {
            let Some(target) = e.target() else { return };
            let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
                return;
            };
            if !input.class_name().contains("task-checkbox") {
                return;
            }
            let start = input
                .get_attribute("data-byte-start")
                .and_then(|s| s.parse::<usize>().ok());
            let end = input
                .get_attribute("data-byte-end")
                .and_then(|s| s.parse::<usize>().ok());
            let (Some(start), Some(end)) = (start, end) else {
                return;
            };

            let current_page = match &*view_mode {
                ViewMode::Page(p) => p.clone(),
                _ => return,
            };
            let Some(updated_content) =
                parsers::toggle_task_at_byte_range(&current_page.content, start, end)
            else {
                return;
            };

            let previous_page = current_page.clone();
            let updated_page = WikiPage {
                path: current_page.path.clone(),
                content: updated_content.clone(),
            };
            view_mode.set(ViewMode::Page(updated_page));

            // Queue latest content and serialize PUTs so rapid taps never race
            *checkbox_queued_content.borrow_mut() = Some(updated_content);
            if *checkbox_in_flight.borrow() {
                return;
            }
            *checkbox_in_flight.borrow_mut() = true;

            let volume = volume.clone();
            let path = path.clone();
            let view_mode = view_mode.clone();
            let sync_trigger = sync_trigger.clone();
            let toast_trigger = toast_trigger.clone();
            let on_require_reauth = on_require_reauth.clone();
            let checkbox_in_flight = checkbox_in_flight.clone();
            let checkbox_queued_content = checkbox_queued_content.clone();
            let checkbox_sync_timer = checkbox_sync_timer.clone();

            wasm_bindgen_futures::spawn_local(async move {
                loop {
                    let next_content = checkbox_queued_content.borrow_mut().take();
                    let Some(content_to_save) = next_content else {
                        break;
                    };
                    let payload = WikiPage {
                        path: path.clone(),
                        content: content_to_save,
                    };
                    let body_str = match serde_json::to_string(&payload) {
                        Ok(b) => b,
                        Err(_) => break,
                    };
                    let req = match Request::put(&format!("/api/wiki/{}/{}", volume, path))
                        .header("Content-Type", "application/json")
                        .body(body_str)
                    {
                        Ok(r) => r,
                        Err(_) => break,
                    };
                    match req.send().await {
                        Ok(r) if r.status() == 401 => {
                            on_require_reauth.emit(());
                            break;
                        }
                        Ok(r) if r.ok() => {
                            // Debounce git sync by 2.5s so rapid taps become 1 commit + 1 push
                            if let Some(ref trigger) = sync_trigger {
                                let trigger = trigger.clone();
                                let path_for_sync = path.clone();
                                *checkbox_sync_timer.borrow_mut() =
                                    Some(gloo_timers::callback::Timeout::new(2500, move || {
                                        trigger.0.emit(Some(format!(
                                            "Update tasks in {}",
                                            path_for_sync
                                        )));
                                    }));
                            }
                        }
                        _ => {
                            view_mode.set(ViewMode::Page(previous_page.clone()));
                            if let Some(ref toast) = toast_trigger {
                                toast.error("Failed to save checkbox change");
                            }
                            break;
                        }
                    }
                }
                *checkbox_in_flight.borrow_mut() = false;
            });
        })
    };

    let on_save = {
        let path = path.clone();
        let volume = volume.clone();
        let view_mode = view_mode.clone();
        let on_edit_toggle = on_edit_toggle.clone();
        let on_require_reauth = on_require_reauth.clone();
        let sync_trigger = sync_trigger.clone();
        let toast_trigger = toast_trigger.clone();
        let save_error = save_error.clone();
        let is_saving = is_saving.clone();
        let pending_save_content = pending_save_content.clone();

        Callback::from(move |new_content: String| {
            let path = path.clone();
            let volume = volume.clone();
            let view_mode = view_mode.clone();
            let on_edit_toggle = on_edit_toggle.clone();
            let on_require_reauth = on_require_reauth.clone();
            let sync_trigger = sync_trigger.clone();
            let toast_trigger = toast_trigger.clone();
            let save_error = save_error.clone();
            let is_saving = is_saving.clone();
            let pending_save_content = pending_save_content.clone();

            // Persist draft before issuing PUT so no edit is ever lost
            let dkey = edit_draft_key(&volume, &path);
            let _ = gloo_storage::LocalStorage::set(&dkey, &new_content);
            *pending_save_content.borrow_mut() = Some(new_content.clone());
            is_saving.set(true);
            save_error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let page = WikiPage {
                    path: path.clone(),
                    content: new_content.clone(),
                };
                let body_str = match serde_json::to_string(&page) {
                    Ok(b) => b,
                    Err(e) => {
                        is_saving.set(false);
                        save_error.set(Some(format!("Failed to serialize page: {}", e)));
                        return;
                    }
                };

                let req = match Request::put(&format!("/api/wiki/{}/{}", volume, path))
                    .header("Content-Type", "application/json")
                    .body(body_str)
                {
                    Ok(r) => r,
                    Err(e) => {
                        is_saving.set(false);
                        save_error.set(Some(format!("Failed to build request: {}", e)));
                        return;
                    }
                };

                match req.send().await {
                    Ok(r) if r.status() == 401 => {
                        is_saving.set(false);
                        // Keep editor + draft open and prompt inline re-auth instead of losing data
                        on_require_reauth.emit(());
                    }
                    Ok(r) if r.ok() => {
                        is_saving.set(false);
                        save_error.set(None);
                        *pending_save_content.borrow_mut() = None;
                        gloo_storage::LocalStorage::delete(&dkey);
                        view_mode.set(ViewMode::Page(WikiPage {
                            path: path.clone(),
                            content: new_content.clone(),
                        }));
                        on_edit_toggle.emit(false);
                        if let Some(ref toast) = toast_trigger {
                            toast.success("Saved");
                        }
                        if let Some(ref trigger) = sync_trigger {
                            trigger.0.emit(Some(format!("Save {}", path)));
                        }
                    }
                    Ok(r) => {
                        is_saving.set(false);
                        save_error.set(Some(format!(
                            "Save failed (HTTP {}). Draft preserved locally.",
                            r.status()
                        )));
                    }
                    Err(e) => {
                        is_saving.set(false);
                        save_error.set(Some(format!(
                            "Network error: {}. Draft preserved locally.",
                            e
                        )));
                    }
                }
            });
        })
    };

    // Auto-retry pending editor save after inline re-auth succeeds
    {
        let on_save = on_save.clone();
        let pending_save_content = pending_save_content.clone();
        use_effect_with(props.reauth_retry_nonce, move |nonce| {
            if *nonce > 0 && is_editing {
                if let Some(pending) = pending_save_content.borrow().clone() {
                    on_save.emit(pending);
                }
            }
            || ()
        });
    }

    let on_retry_save = {
        let on_save = on_save.clone();
        let pending_save_content = pending_save_content.clone();
        Callback::from(move |_| {
            if let Some(pending) = pending_save_content.borrow().clone() {
                on_save.emit(pending);
            } else {
                triggerSave("code-editor");
            }
        })
    };

    if is_editing {
        let display_path = format!("{}:/{}", volume, path);
        match &*view_mode {
            ViewMode::Loading => html! {
                <div class="wiki-editor">
                    if !is_mobile {
                        <div class="toolbar">
                            <span class="path">{ &display_path }</span>
                        </div>
                    }
                    <div class="loading">{ "Loading..." }</div>
                </div>
            },
            ViewMode::Error(msg) => html! {
                <div class="wiki-editor">
                    <div class="toolbar">
                        <span class="path">{ &display_path }</span>
                        <div class="toolbar-controls">
                            <button class="btn" onclick={let on_edit_toggle = on_edit_toggle.clone(); move |_| on_edit_toggle.emit(false)} aria-label="Close error">{ "Close" }</button>
                        </div>
                    </div>
                    <div class="error-viewer" role="alert">
                        <h3>{ "Error loading file for editing" }</h3>
                        <p>{ msg }</p>
                    </div>
                </div>
            },
            _ => {
                let server_content = match &*view_mode {
                    ViewMode::Page(p) => p.content.clone(),
                    _ => String::new(),
                };
                // Restore any unsaved draft from localStorage if present
                let current_content =
                    gloo_storage::LocalStorage::get::<String>(&edit_draft_key(&volume, &path))
                        .ok()
                        .filter(|d| !d.is_empty())
                        .unwrap_or(server_content);

                html! {
                     <div class={classes!("wiki-editor", if is_mobile { "mobile-editor-shell" } else { "" })}>
                        if !is_mobile {
                            <div class="toolbar">
                                <span class="path">
                                    { &display_path }
                                </span>
                                <div class="toolbar-controls">
                                    <button class="btn" onclick={let on_edit_toggle = on_edit_toggle.clone(); move |_| on_edit_toggle.emit(false)} aria-label="Cancel editing">{ "Cancel" }</button>
                                    <button class="btn btn-primary" onclick={Callback::from(|_| triggerSave("code-editor"))} aria-label="Save changes">{ "Save" }</button>
                                </div>
                            </div>
                        }
                        <Editor
                            key={path.clone()}
                            volume={volume}
                            path={path.clone()}
                            content={current_content}
                            on_save={on_save}
                            vim_mode={vim_mode}
                            is_mobile={is_mobile}
                            on_edit_toggle={on_edit_toggle}
                            save_error={(*save_error).clone()}
                            is_saving={*is_saving}
                            on_retry_save={on_retry_save}
                            on_clear_save_error={let save_error = save_error.clone(); Callback::from(move |_| save_error.set(None))}
                        />
                     </div>
                }
            }
        }
    } else {
        let display_path = format!("{}:/{}", volume, path);
        match &*view_mode {
            ViewMode::Loading => html! {
                <div class="wiki-viewer">
                    if !is_mobile {
                        <div class="toolbar">
                            <span class="path">{ &display_path }</span>
                        </div>
                    }
                    <div class="loading">{ "Loading..." }</div>
                </div>
            },
            ViewMode::Page(page) => {
                let ext = std::path::Path::new(&page.path)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();

                let render_content = match ext.as_str() {
                    "" | "md" | "markdown" => {
                        html! { <div ref={markdown_ref.clone()} onchange={on_markdown_change}></div> }
                    }
                    "json" | "toml" | "yaml" | "yml" | "opml" => html! {
                        <pre><code class={format!("language-{}", ext)}>{ &page.content }</code></pre>
                    },
                    "mermaid" | "mmd" => html! {
                        <div class="mermaid">{ &page.content }</div>
                    },
                    "dot" => html! {
                        <div id="graphviz-container"></div>
                    },
                    "drawio" | "dio" => html! {
                        <div id="drawio-container"></div>
                    },
                    _ => html! {
                        <pre><code>{ &page.content }</code></pre>
                    },
                };

                html! {
                    <div class="wiki-viewer">
                        if !is_mobile {
                            <div class="toolbar">
                                <span class="path">
                                    { &display_path }
                                </span>
                                <div class="toolbar-controls">
                                    <button class="btn" onclick={on_edit_click} aria-label={format!("Edit page {}", &path)}>{ "Edit" }</button>
                                    <button class="btn" onclick={on_rename_click.clone()} aria-label={format!("Rename page {}", &path)}>{ "Rename" }</button>
                                    <button class="btn btn-danger" onclick={on_delete_click.clone()} aria-label={format!("Delete page {}", &path)}>{ "Delete" }</button>
                                </div>
                            </div>
                        }
                        <div class="markdown-body">
                            { render_content }
                        </div>
                    </div>
                }
            }
            ViewMode::Image(url) => html! {
                <div class="wiki-viewer">
                    if !is_mobile {
                        <div class="toolbar">
                            <span class="path">{ &display_path }</span>
                            <div class="toolbar-controls">
                                <button class="btn btn-danger" onclick={on_delete_click.clone()} aria-label={format!("Delete page {}", &path)}>{ "Delete" }</button>
                            </div>
                        </div>
                    }
                    <div class="image-viewer">
                        <img src={url.clone()} alt={path.clone()} />
                    </div>
                </div>
            },
            ViewMode::Pdf(url) => html! {
                <div class="wiki-viewer">
                    if !is_mobile {
                        <div class="toolbar">
                            <span class="path">{ &display_path }</span>
                            <div class="toolbar-controls">
                                <button class="btn btn-danger" onclick={on_delete_click.clone()} aria-label={format!("Delete page {}", &path)}>{ "Delete" }</button>
                            </div>
                        </div>
                    }
                    <div class="pdf-viewer">
                        <embed src={url.clone()} type="application/pdf" width="100%" height="800px" />
                    </div>
                </div>
            },
            ViewMode::Error(msg) => html! {
                <div class="error-viewer" role="alert">
                    <h3>{ "Error displaying file" }</h3>
                    <p>{ msg }</p>
                </div>
            },
            ViewMode::NotFound(p) => html! {
                <div class="wiki-viewer">
                    if !is_mobile {
                        <div class="toolbar">
                            <span class="path">{ format!("{}:/{}", volume, p) }</span>
                        </div>
                    }
                    <div class="markdown-body text-center mt-8">
                        <h2>{ "Page Not Found" }</h2>
                        <p>{ format!("The page '{}' does not exist yet.", p) }</p>
                        <button class="btn btn-primary" onclick={on_edit_click} aria-label={format!("Create page {}", &path)}>
                            { "Create this page" }
                        </button>
                    </div>
                </div>
            },
        }
    }
}

#[derive(Properties, PartialEq, Clone)]
struct EditorProps {
    volume: String,
    path: String,
    content: String,
    on_save: Callback<String>,
    vim_mode: bool,
    is_mobile: bool,
    on_edit_toggle: Callback<bool>,
    save_error: Option<String>,
    is_saving: bool,
    on_retry_save: Callback<()>,
    on_clear_save_error: Callback<()>,
}

#[function_component(Editor)]
fn editor(props: &EditorProps) -> Html {
    let volume = props.volume.clone();
    let path = props.path.clone();
    let content = props.content.clone();
    let initial_content = use_state(|| content.clone());
    let on_save = props.on_save.clone();
    let vim_mode = props.vim_mode;
    let is_mobile = props.is_mobile;
    let on_edit_toggle = props.on_edit_toggle.clone();
    let is_preview_open = use_state(|| false);
    let show_discard_confirm = use_state(|| false);
    let live_content = use_state(|| content.clone());

    // Store the closure in a ref to keep it alive
    let closure_ref = use_mut_ref(|| Option::<Closure<dyn FnMut(String)>>::None);
    let quit_closure_ref = use_mut_ref(|| Option::<Closure<dyn FnMut()>>::None);
    let change_closure_ref = use_mut_ref(|| Option::<Closure<dyn FnMut()>>::None);

    let live_content_for_effect = live_content.clone();
    let draft_vol = volume.clone();
    let draft_path = path.clone();
    use_effect_with(vim_mode, move |&vim_mode| {
        let on_save = on_save.clone();
        let on_edit_toggle = on_edit_toggle.clone();
        let content_initial = content.clone();

        let closure = Closure::wrap(Box::new(move |text: String| {
            on_save.emit(text);
        }) as Box<dyn FnMut(String)>);

        let quit_closure = Closure::wrap(Box::new(move || {
            let confirmed = getEditorContent("code-editor") == content_initial;

            if confirmed
                || gloo_dialogs::confirm("You have unsaved changes. Are you sure you want to quit?")
            {
                on_edit_toggle.emit(false);
            }
        }) as Box<dyn FnMut()>);

        setupEditor("code-editor", &content, &closure, vim_mode, &quit_closure);

        let live_content_inner = live_content_for_effect.clone();
        let dkey = edit_draft_key(&draft_vol, &draft_path);
        let change_closure = Closure::wrap(Box::new(move || {
            let current_val = getEditorContent("code-editor");
            let _ = gloo_storage::LocalStorage::set(&dkey, &current_val);
            live_content_inner.set(current_val);
        }) as Box<dyn FnMut()>);

        onEditorChange("code-editor", &change_closure);

        *closure_ref.borrow_mut() = Some(closure);
        *quit_closure_ref.borrow_mut() = Some(quit_closure);
        *change_closure_ref.borrow_mut() = Some(change_closure);

        move || {
            destroyEditor("code-editor");
            *closure_ref.borrow_mut() = None;
            *quit_closure_ref.borrow_mut() = None;
            *change_closure_ref.borrow_mut() = None;
        }
    });

    let prevent_blur = Callback::from(|e: MouseEvent| {
        e.prevent_default();
    });

    let on_bold_click = Callback::from(|_| {
        wrapSelection("code-editor", "**", "**");
    });

    let on_italic_click = Callback::from(|_| {
        wrapSelection("code-editor", "_", "_");
    });

    let on_code_click = Callback::from(|_| {
        wrapSelection("code-editor", "`", "`");
    });

    let on_link_click = Callback::from(|_| {
        wrapSelection("code-editor", "[[", "]]");
    });

    let on_checklist_click = Callback::from(|_| {
        toggleLinePrefix("code-editor", "- [ ] ");
    });

    let on_bullet_click = Callback::from(|_| {
        toggleLinePrefix("code-editor", "- ");
    });

    let on_indent_click = Callback::from(|_| {
        indentSelection("code-editor");
    });

    let on_outdent_click = Callback::from(|_| {
        outdentSelection("code-editor");
    });

    let on_h1_click = Callback::from(|_| {
        toggleHeader("code-editor", 1);
    });

    let on_h2_click = Callback::from(|_| {
        toggleHeader("code-editor", 2);
    });

    let on_h3_click = Callback::from(|_| {
        toggleHeader("code-editor", 3);
    });

    let on_date_click = Callback::from(|_| {
        insertDateTime("code-editor");
    });

    let on_undo_click = Callback::from(|_| {
        triggerUndo("code-editor");
    });

    let on_redo_click = Callback::from(|_| {
        triggerRedo("code-editor");
    });

    let on_preview_toggle = {
        let is_preview_open = is_preview_open.clone();
        Callback::from(move |_| {
            is_preview_open.set(!*is_preview_open);
        })
    };

    let on_mobile_done = {
        let initial_content = initial_content.clone();
        let on_edit_toggle = props.on_edit_toggle.clone();
        let volume = volume.clone();
        let path = path.clone();
        Callback::from(move |_| {
            let current = getEditorContent("code-editor");
            if current == *initial_content {
                gloo_storage::LocalStorage::delete(edit_draft_key(&volume, &path));
                on_edit_toggle.emit(false);
            } else {
                triggerSave("code-editor");
            }
        })
    };

    let on_mobile_discard = {
        let initial_content = initial_content.clone();
        let show_discard_confirm = show_discard_confirm.clone();
        let on_edit_toggle = props.on_edit_toggle.clone();
        let volume = volume.clone();
        let path = path.clone();
        Callback::from(move |_| {
            let current = getEditorContent("code-editor");
            if current == *initial_content {
                gloo_storage::LocalStorage::delete(edit_draft_key(&volume, &path));
                on_edit_toggle.emit(false);
            } else {
                show_discard_confirm.set(true);
            }
        })
    };

    let on_confirm_discard = {
        let show_discard_confirm = show_discard_confirm.clone();
        let on_edit_toggle = props.on_edit_toggle.clone();
        let volume = volume.clone();
        let path = path.clone();
        Callback::from(move |_| {
            show_discard_confirm.set(false);
            gloo_storage::LocalStorage::delete(edit_draft_key(&volume, &path));
            on_edit_toggle.emit(false);
        })
    };

    let preview_html = if *is_preview_open {
        let html_output = parsers::render_markdown_html(&live_content, &volume, &path, false);

        match gloo_utils::document().create_element("div") {
            Ok(div) => {
                div.set_inner_html(&html_output);
                html! { <div class="markdown-body preview-pane h-full">{ Html::VRef(div.into()) }</div> }
            }
            Err(_) => html! { <div>{ "Failed to create markdown container." }</div> },
        }
    } else {
        html! {}
    };

    let ondragover = Callback::from(|e: web_sys::DragEvent| {
        e.prevent_default();
    });

    let ondragenter = Callback::from(|e: web_sys::DragEvent| {
        e.prevent_default();
    });

    let sync_trigger = use_context::<SyncTrigger>();
    let ondrop = {
        let volume = volume.clone();
        let sync_trigger = sync_trigger.clone();
        Callback::from(move |e: web_sys::DragEvent| {
            e.prevent_default();
            if let Some(dt) = e.data_transfer() {
                if let Some(files) = dt.files() {
                    if files.length() > 0 {
                        if let Some(file) = files.item(0) {
                            let filename = file.name();
                            let volume_clone = volume.clone();
                            let sync_trigger = sync_trigger.clone();
                            wasm_bindgen_futures::spawn_local(async move {
                                let url = format!(
                                    "/api/upload/{}/assets/images/{}",
                                    volume_clone, filename
                                );
                                let req_res = Request::post(&url).body(file);

                                let req = match req_res {
                                    Ok(r) => r,
                                    Err(e) => {
                                        gloo_dialogs::alert(&format!(
                                            "Failed to build request: {}",
                                            e
                                        ));
                                        return;
                                    }
                                };

                                match req.send().await {
                                    Ok(resp) if resp.ok() => {
                                        let markdown_image =
                                            format!("![{}](assets/images/{})", filename, filename);
                                        insertTextAtCursor("code-editor", &markdown_image);
                                        if let Some(ref trigger) = sync_trigger {
                                            trigger.0.emit(Some(format!(
                                                "Upload assets/images/{}",
                                                filename
                                            )));
                                        }
                                    }
                                    Ok(resp) => {
                                        gloo_dialogs::alert(&format!(
                                            "Upload failed: {}",
                                            resp.status()
                                        ));
                                    }
                                    Err(err) => {
                                        gloo_dialogs::alert(&format!("Upload error: {}", err));
                                    }
                                }
                            });
                        }
                    }
                }
            }
        })
    };

    html! {
        <div class="editor-container" ondragover={ondragover} ondragenter={ondragenter} ondrop={ondrop}>
            if is_mobile {
                <header class="mobile-header mobile-header--pinned">
                    <button
                        class="btn btn-ghost btn-sm"
                        type="button"
                        style="min-height: 44px;"
                        onclick={on_mobile_discard}
                        disabled={props.is_saving}
                    >
                        { "Discard" }
                    </button>

                    <div class="segmented-control" role="tablist" aria-label="Editor mode">
                        <button
                            class={classes!("segmented-option", if !*is_preview_open { "active" } else { "" })}
                            type="button"
                            role="tab"
                            aria-selected={(!*is_preview_open).to_string()}
                            onclick={let is_preview_open = is_preview_open.clone(); move |_| is_preview_open.set(false)}
                        >
                            { "Edit" }
                        </button>
                        <button
                            class={classes!("segmented-option", if *is_preview_open { "active" } else { "" })}
                            type="button"
                            role="tab"
                            aria-selected={(*is_preview_open).to_string()}
                            onclick={let is_preview_open = is_preview_open.clone(); move |_| is_preview_open.set(true)}
                        >
                            { "Preview" }
                        </button>
                    </div>

                    <button
                        class="btn btn-primary btn-sm"
                        type="button"
                        style="min-height: 44px; padding: 0 14px;"
                        onclick={on_mobile_done}
                        disabled={props.is_saving}
                    >
                        { if props.is_saving { "Saving..." } else { "Done" } }
                    </button>
                </header>
            }

            if *show_discard_confirm {
                <div class="inline-banner inline-banner--warning m-0" style="border-radius: 0; border-left: 0; border-right: 0;" role="alert">
                    <div class="inline-banner-body">
                        <IconAlertCircle size={16} />
                        <span>{ "Discard unsaved changes?" }</span>
                    </div>
                    <div class="inline-banner-actions">
                        <button
                            class="btn btn-sm btn-ghost"
                            type="button"
                            onclick={let show_discard_confirm = show_discard_confirm.clone(); move |_| show_discard_confirm.set(false)}
                        >
                            { "Keep" }
                        </button>
                        <button
                            class="btn btn-sm btn-danger"
                            type="button"
                            onclick={on_confirm_discard}
                        >
                            { "Discard" }
                        </button>
                    </div>
                </div>
            }

            if let Some(err) = &props.save_error {
                <div class="inline-banner inline-banner--error m-0" style="border-radius: 0; border-left: 0; border-right: 0;" role="alert">
                    <div class="inline-banner-body">
                        <IconAlertCircle size={16} />
                        <span>{ err }</span>
                    </div>
                    <div class="inline-banner-actions">
                        <button
                            class="btn btn-sm btn-danger"
                            type="button"
                            onclick={let cb = props.on_retry_save.clone(); move |_| cb.emit(())}
                        >
                            { "Retry" }
                        </button>
                        <button
                            class="btn btn-sm btn-ghost"
                            type="button"
                            onclick={let cb = props.on_clear_save_error.clone(); move |_| cb.emit(())}
                        >
                            { "Dismiss" }
                        </button>
                    </div>
                </div>
            }

            if !is_mobile {
                <div class="editor-toolbar-actions">
                    <div class="btn-group">
                        <button class="btn" onclick={on_undo_click.clone()} title="Undo (u)" aria-label="Undo">{"Undo"}</button>
                        <button class="btn" onclick={on_redo_click.clone()} title="Redo (Ctrl+R)" aria-label="Redo">{"Redo"}</button>
                    </div>
                    <div class="btn-group">
                        <button class="btn" onclick={on_bold_click.clone()} title="Bold" aria-label="Bold"><strong>{"B"}</strong></button>
                        <button class="btn" onclick={on_italic_click.clone()} title="Italic" aria-label="Italic"><em>{"I"}</em></button>
                        <button class="btn" onclick={on_link_click.clone()} title="Insert Link" aria-label="Insert Link">{"Link"}</button>
                    </div>
                    <div class="btn-group">
                        <button class="btn" onclick={on_h1_click} title="Heading 1" aria-label="Heading 1">{"H1"}</button>
                        <button class="btn" onclick={on_h2_click.clone()} title="Heading 2" aria-label="Heading 2">{"H2"}</button>
                        <button class="btn" onclick={on_h3_click} title="Heading 3" aria-label="Heading 3">{"H3"}</button>
                    </div>
                    <div class="btn-group">
                        <button class="btn" onclick={on_date_click.clone()} title="Insert Date/Time" aria-label="Insert Date/Time">{"Date"}</button>
                    </div>
                    <div class="btn-group ml-auto">
                        <button class={classes!("btn", if *is_preview_open { "btn-primary" } else { "" })} onclick={on_preview_toggle} title="Toggle Preview" aria-label="Toggle Preview" aria-pressed={(*is_preview_open).to_string()}>
                            {"Preview"}
                        </button>
                    </div>
                </div>
            }

            <div class={classes!("editor-wrapper", if !is_mobile && *is_preview_open { "editor-split-container" } else { "" })}>
                <div class={classes!("editor-pane", if is_mobile && *is_preview_open { "d-none" } else { "" })}>
                    <textarea id="code-editor" aria-label="Markdown editor" />
                    if !is_mobile {
                        <p class="editor-help">
                            { if vim_mode { "Vim Mode: u to undo, Ctrl+R to redo, :w or Ctrl+S to save" } else { "Ctrl+S to save" } }
                        </p>
                    }
                </div>
                { preview_html }
            </div>

            if is_mobile && !*is_preview_open {
                <div class="editor-accessory-bar" role="toolbar" aria-label="Markdown formatting">
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_checklist_click} aria-label="Toggle checklist" title="Checklist">
                        <IconChecklist size={16} />
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_bullet_click} aria-label="Toggle bullet list" title="Bullet">
                        <IconList size={16} />
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_date_click} aria-label="Insert timestamp" title="Timestamp">
                        <IconCalendar size={16} />
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_link_click} aria-label="Insert wikilink" title="Wikilink">
                        <IconLink size={16} />
                    </button>
                    <div class="accessory-divider" />
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_h2_click} aria-label="Toggle heading" title="Heading">
                        { "H2" }
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_bold_click} aria-label="Bold" title="Bold">
                        <strong>{ "B" }</strong>
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_italic_click} aria-label="Italic" title="Italic">
                        <em>{ "I" }</em>
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_code_click} aria-label="Inline code" title="Code">
                        <IconCode size={16} />
                    </button>
                    <div class="accessory-divider" />
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_indent_click} aria-label="Indent" title="Indent">
                        <IconIndent size={16} />
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_outdent_click} aria-label="Outdent" title="Outdent">
                        <IconOutdent size={16} />
                    </button>
                    <div class="accessory-divider" />
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur.clone()} onclick={on_undo_click} aria-label="Undo" title="Undo">
                        <IconUndo size={16} />
                    </button>
                    <button class="accessory-btn" type="button" onmousedown={prevent_blur} onclick={on_redo_click} aria-label="Redo" title="Redo">
                        <IconRedo size={16} />
                    </button>
                </div>
            }
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipad_os_safari_macintel_with_touch_is_desktop() {
        let ua = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15";
        assert!(is_ipad_from_signals(ua, "MacIntel", 5));
        assert!(!is_touch_or_mobile_from_signals(
            true, true, ua, "MacIntel", 5
        ));
        assert!(!is_touch_or_mobile_from_signals(
            false, true, ua, "MacIntel", 5
        ));
    }

    #[test]
    fn ipad_explicit_ua_is_desktop() {
        let ua = "Mozilla/5.0 (iPad; CPU OS 16_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/115.0 Mobile/15E148 Safari/604.1";
        assert!(is_ipad_from_signals(ua, "iPad", 5));
        assert!(!is_touch_or_mobile_from_signals(true, true, ua, "iPad", 5));
    }

    #[test]
    fn iphone_remains_mobile() {
        let ua = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";
        assert!(!is_ipad_from_signals(ua, "iPhone", 5));
        assert!(is_touch_or_mobile_from_signals(true, true, ua, "iPhone", 5));
    }

    #[test]
    fn android_phone_remains_mobile() {
        let ua = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36";
        assert!(!is_ipad_from_signals(ua, "Linux armv81", 5));
        assert!(is_touch_or_mobile_from_signals(
            true,
            true,
            ua,
            "Linux armv81",
            5
        ));
    }

    #[test]
    fn mac_desktop_remains_desktop() {
        let ua = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15";
        assert!(!is_ipad_from_signals(ua, "MacIntel", 0));
        assert!(!is_touch_or_mobile_from_signals(
            false, false, ua, "MacIntel", 0
        ));
    }
}
