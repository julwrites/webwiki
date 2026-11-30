use crate::components::icons::{
    IconAlertCircle, IconAlignLeft, IconCalendar, IconChecklist, IconList, IconX,
};
use crate::components::mobile_header::format_page_title;
use crate::components::toast::ToastTrigger;
use crate::hooks::SyncTrigger;
use common::{AppendRequest, WikiPage};
use gloo_net::http::Request;
use gloo_storage::Storage;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AppendFormat {
    Timestamp,
    Bullet,
    Checklist,
    Plain,
}

impl AppendFormat {
    fn as_str(self) -> &'static str {
        match self {
            AppendFormat::Timestamp => "timestamp",
            AppendFormat::Bullet => "bullet",
            AppendFormat::Checklist => "checklist",
            AppendFormat::Plain => "plain",
        }
    }

    fn from_str(s: &str) -> Self {
        match s {
            "bullet" => AppendFormat::Bullet,
            "checklist" => AppendFormat::Checklist,
            "plain" => AppendFormat::Plain,
            _ => AppendFormat::Timestamp,
        }
    }
}

fn format_current_timestamp() -> String {
    let now = js_sys::Date::new_0();
    let days = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let year = now.get_full_year();
    let month = now.get_month() + 1;
    let date = now.get_date();
    let day = days.get(now.get_day() as usize).copied().unwrap_or("Sun");
    let raw_hours = now.get_hours();
    let minutes = now.get_minutes();
    let ampm = if raw_hours >= 12 { "PM" } else { "AM" };
    let hours = match raw_hours % 12 {
        0 => 12,
        h => h,
    };
    format!(
        "{:04}-{:02}-{:02} {} {:02}:{:02} {}",
        year, month, date, day, hours, minutes, ampm
    )
}

fn detect_default_format(page_content: &str) -> AppendFormat {
    if let Some(last_line) = page_content.lines().rev().find(|l| !l.trim().is_empty()) {
        let t = last_line.trim_start();
        if t.starts_with("- [ ] ") || t.starts_with("- [x] ") || t.starts_with("- [X] ") {
            return AppendFormat::Checklist;
        }
        if t.starts_with("- ") || t.starts_with("* ") {
            return AppendFormat::Bullet;
        }
    }
    if let Ok(saved) = gloo_storage::LocalStorage::get::<String>("quick_append_last_format") {
        return AppendFormat::from_str(&saved);
    }
    AppendFormat::Timestamp
}

fn build_append_markdown(format: AppendFormat, text: &str) -> String {
    let trimmed = text.trim();
    match format {
        AppendFormat::Timestamp => {
            let ts = format_current_timestamp();
            format!("## {}\n{}", ts, trimmed)
        }
        AppendFormat::Bullet => trimmed
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| format!("- {}", l.trim()))
            .collect::<Vec<_>>()
            .join("\n"),
        AppendFormat::Checklist => trimmed
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| format!("- [ ] {}", l.trim()))
            .collect::<Vec<_>>()
            .join("\n"),
        AppendFormat::Plain => trimmed.to_string(),
    }
}

fn draft_key(volume: &str, path: &str) -> String {
    format!("webwiki_append_draft:{}:{}", volume, path)
}

#[derive(Properties, PartialEq)]
pub struct QuickAppendSheetProps {
    pub is_open: bool,
    pub volume: String,
    pub path: String,
    pub current_content: String,
    pub on_close: Callback<()>,
    pub on_appended: Callback<WikiPage>,
    pub on_require_reauth: Callback<()>,
    pub retry_nonce: u32,
}

#[function_component(QuickAppendSheet)]
pub fn quick_append_sheet(props: &QuickAppendSheetProps) -> Html {
    let text = use_state(String::new);
    let format = use_state(|| AppendFormat::Timestamp);
    let is_saving = use_state(|| false);
    let error = use_state(|| Option::<String>::None);
    let draft_restored = use_state(|| false);
    let textarea_ref = use_node_ref();

    let sync_trigger = use_context::<SyncTrigger>();
    let toast_trigger = use_context::<ToastTrigger>();

    // Initialize format, restore draft, and focus textarea on open
    {
        let text = text.clone();
        let format = format.clone();
        let error = error.clone();
        let draft_restored = draft_restored.clone();
        let textarea_ref = textarea_ref.clone();
        let volume = props.volume.clone();
        let path = props.path.clone();
        let current_content = props.current_content.clone();
        use_effect_with(
            (props.is_open, volume.clone(), path.clone()),
            move |(is_open, vol, p)| {
                if *is_open {
                    error.set(None);
                    format.set(detect_default_format(&current_content));
                    if let Ok(saved) = gloo_storage::LocalStorage::get::<String>(&draft_key(vol, p))
                    {
                        if !saved.is_empty() {
                            text.set(saved);
                            draft_restored.set(true);
                        } else {
                            text.set(String::new());
                            draft_restored.set(false);
                        }
                    } else {
                        text.set(String::new());
                        draft_restored.set(false);
                    }
                    let ta_ref = textarea_ref.clone();
                    let timeout = gloo_timers::callback::Timeout::new(60, move || {
                        if let Some(el) = ta_ref.cast::<HtmlTextAreaElement>() {
                            let _ = el.focus();
                        }
                    });
                    timeout.forget();
                }
                || ()
            },
        );
    }

    let do_append = {
        let text = text.clone();
        let format = format.clone();
        let is_saving = is_saving.clone();
        let error = error.clone();
        let volume = props.volume.clone();
        let path = props.path.clone();
        let on_appended = props.on_appended.clone();
        let on_close = props.on_close.clone();
        let on_require_reauth = props.on_require_reauth.clone();
        let sync_trigger = sync_trigger.clone();
        let toast_trigger = toast_trigger.clone();

        Callback::from(move |_: ()| {
            if *is_saving || text.trim().is_empty() {
                return;
            }
            let raw_text = (*text).clone();
            let fmt = *format;
            let volume = volume.clone();
            let path = path.clone();
            let is_saving = is_saving.clone();
            let error = error.clone();
            let text_handle = text.clone();
            let on_appended = on_appended.clone();
            let on_close = on_close.clone();
            let on_require_reauth = on_require_reauth.clone();
            let sync_trigger = sync_trigger.clone();
            let toast_trigger = toast_trigger.clone();

            // Persist draft before issuing network request
            let key = draft_key(&volume, &path);
            let _ = gloo_storage::LocalStorage::set(&key, &raw_text);
            let _ = gloo_storage::LocalStorage::set("quick_append_last_format", fmt.as_str());

            let addition = build_append_markdown(fmt, &raw_text);
            is_saving.set(true);
            error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("/api/append/{}/{}", volume, path);
                let payload = AppendRequest { content: addition };
                match Request::post(&url).json(&payload) {
                    Ok(req) => match req.send().await {
                        Ok(resp) if resp.status() == 401 => {
                            is_saving.set(false);
                            on_require_reauth.emit(());
                        }
                        Ok(resp) if resp.ok() => {
                            is_saving.set(false);
                            gloo_storage::LocalStorage::delete(&key);
                            text_handle.set(String::new());
                            if let Ok(updated_page) = resp.json::<WikiPage>().await {
                                on_appended.emit(updated_page);
                            }
                            if let Some(ref trigger) = sync_trigger {
                                trigger.0.emit(Some(format!("Append to {}", path)));
                            }
                            if let Some(ref toast) = toast_trigger {
                                let (title, _) = format_page_title(&path);
                                toast.success(format!("Appended to {}", title));
                            }
                            on_close.emit(());
                        }
                        Ok(resp) => {
                            is_saving.set(false);
                            error.set(Some(format!(
                                "Append failed (HTTP {}). Draft preserved.",
                                resp.status()
                            )));
                        }
                        Err(e) => {
                            is_saving.set(false);
                            error.set(Some(format!("Network error: {}. Draft preserved.", e)));
                        }
                    },
                    Err(e) => {
                        is_saving.set(false);
                        error.set(Some(format!("Request error: {}", e)));
                    }
                }
            });
        })
    };

    // Auto-retry after successful inline re-auth
    {
        let do_append = do_append.clone();
        let is_open = props.is_open;
        use_effect_with(props.retry_nonce, move |nonce| {
            if *nonce > 0 && is_open {
                do_append.emit(());
            }
            || ()
        });
    }

    if !props.is_open {
        return html! {};
    }

    let (title, _) = format_page_title(&props.path);

    let on_input = {
        let text = text.clone();
        let volume = props.volume.clone();
        let path = props.path.clone();
        Callback::from(move |e: InputEvent| {
            let ta: HtmlTextAreaElement = e.target_unchecked_into();
            let val = ta.value();
            let _ = gloo_storage::LocalStorage::set(draft_key(&volume, &path), &val);
            text.set(val);
        })
    };

    let select_format = |target: AppendFormat| {
        let format = format.clone();
        Callback::from(move |_: MouseEvent| {
            format.set(target);
            let _ = gloo_storage::LocalStorage::set("quick_append_last_format", target.as_str());
        })
    };

    let prevent_blur = Callback::from(|e: MouseEvent| {
        e.prevent_default();
    });

    let placeholder = match *format {
        AppendFormat::Timestamp => "Add timestamped note...",
        AppendFormat::Bullet => "Add bullet item...",
        AppendFormat::Checklist => "Add checklist task...",
        AppendFormat::Plain => "Add note text...",
    };

    let preview_prefix = match *format {
        AppendFormat::Timestamp => format!("## {}", format_current_timestamp()),
        AppendFormat::Bullet => "- <item>".to_string(),
        AppendFormat::Checklist => "- [ ] <task>".to_string(),
        AppendFormat::Plain => "Plain paragraph".to_string(),
    };

    let on_close = props.on_close.clone();

    html! {
        <>
            <div class="sheet-backdrop" onclick={let on_close = on_close.clone(); move |_| on_close.emit(())} />
            <div class="sheet" role="dialog" aria-modal="true" aria-label={format!("Appending to {}", title)}>
                <div class="sheet-handle" />
                <div class="sheet-header">
                    <div class="sheet-title">{ format!("Appending to {}", title) }</div>
                    <button
                        class="btn-icon btn-icon-touch"
                        type="button"
                        onclick={move |_| on_close.emit(())}
                        aria-label="Close Quick Append"
                    >
                        <IconX size={18} />
                    </button>
                </div>

                <div class="sheet-body">
                    if *draft_restored {
                        <div class="inline-banner inline-banner--info mb-2" role="status">
                            <div class="inline-banner-body"><span>{ "Draft restored" }</span></div>
                            <button
                                class="btn btn-sm btn-ghost"
                                type="button"
                                onclick={let draft_restored = draft_restored.clone(); move |_| draft_restored.set(false)}
                            >
                                { "Dismiss" }
                            </button>
                        </div>
                    }

                    if let Some(err) = &*error {
                        <div class="inline-banner inline-banner--error mb-2" role="alert">
                            <div class="inline-banner-body">
                                <IconAlertCircle size={16} />
                                <span>{ err }</span>
                            </div>
                            <div class="inline-banner-actions">
                                <button
                                    class="btn btn-sm btn-danger"
                                    type="button"
                                    onclick={let do_append = do_append.clone(); move |_| do_append.emit(())}
                                >
                                    { "Retry" }
                                </button>
                            </div>
                        </div>
                    }

                    <div class="chip-group mb-3" role="radiogroup" aria-label="Append format">
                        <button
                            class={classes!("chip", if *format == AppendFormat::Timestamp { "active" } else { "" })}
                            type="button"
                            role="radio"
                            aria-checked={(*format == AppendFormat::Timestamp).to_string()}
                            onmousedown={prevent_blur.clone()}
                            onclick={select_format(AppendFormat::Timestamp)}
                        >
                            <IconCalendar size={14} />
                            <span>{ "Timestamp" }</span>
                        </button>
                        <button
                            class={classes!("chip", if *format == AppendFormat::Bullet { "active" } else { "" })}
                            type="button"
                            role="radio"
                            aria-checked={(*format == AppendFormat::Bullet).to_string()}
                            onmousedown={prevent_blur.clone()}
                            onclick={select_format(AppendFormat::Bullet)}
                        >
                            <IconList size={14} />
                            <span>{ "Bullet" }</span>
                        </button>
                        <button
                            class={classes!("chip", if *format == AppendFormat::Checklist { "active" } else { "" })}
                            type="button"
                            role="radio"
                            aria-checked={(*format == AppendFormat::Checklist).to_string()}
                            onmousedown={prevent_blur.clone()}
                            onclick={select_format(AppendFormat::Checklist)}
                        >
                            <IconChecklist size={14} />
                            <span>{ "Checklist" }</span>
                        </button>
                        <button
                            class={classes!("chip", if *format == AppendFormat::Plain { "active" } else { "" })}
                            type="button"
                            role="radio"
                            aria-checked={(*format == AppendFormat::Plain).to_string()}
                            onmousedown={prevent_blur}
                            onclick={select_format(AppendFormat::Plain)}
                        >
                            <IconAlignLeft size={14} />
                            <span>{ "Plain" }</span>
                        </button>
                    </div>

                    <textarea
                        ref={textarea_ref}
                        rows="3"
                        value={(*text).clone()}
                        oninput={on_input}
                        placeholder={placeholder}
                        readonly={*is_saving}
                        style="min-height: 84px; max-height: 28dvh; resize: none;"
                    />
                </div>

                <div class="sheet-footer">
                    <span
                        class="text-sm text-muted"
                        style="font-family: var(--font-mono); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1;"
                    >
                        { preview_prefix }
                    </span>
                    <button
                        class="btn btn-primary"
                        type="button"
                        disabled={*is_saving || text.trim().is_empty()}
                        onclick={let do_append = do_append.clone(); move |_| do_append.emit(())}
                        style="min-height: 44px; min-width: 96px;"
                    >
                        { if *is_saving { "Appending..." } else { "Append" } }
                    </button>
                </div>
            </div>
        </>
    }
}
