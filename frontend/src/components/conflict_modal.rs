use common::{
    ConflictFile, ConflictResolution, ResolveConflictRequest, ResolveConflictResponse, WikiPage,
};
use gloo_net::http::Request;
use gloo_storage::{LocalStorage, Storage};
use std::collections::HashMap;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ConflictModalProps {
    pub volume: String,
    pub message: String,
    pub conflicts: Vec<ConflictFile>,
    pub on_close: Callback<()>,
    pub on_resolved: Callback<Vec<WikiPage>>,
}

#[function_component(ConflictModal)]
pub fn conflict_modal(props: &ConflictModalProps) -> Html {
    let choices = use_state(|| {
        let mut map = HashMap::new();
        for c in &props.conflicts {
            map.insert(c.path.clone(), ConflictResolution::Ours);
        }
        map
    });
    let is_resolving = use_state(|| false);
    let error = use_state(String::new);

    let on_select = {
        let choices = choices.clone();
        Callback::from(move |(path, resolution): (String, ConflictResolution)| {
            let mut next = (*choices).clone();
            next.insert(path, resolution);
            choices.set(next);
        })
    };

    let on_apply = {
        let volume = props.volume.clone();
        let choices = choices.clone();
        let is_resolving = is_resolving.clone();
        let error = error.clone();
        let on_resolved = props.on_resolved.clone();

        Callback::from(move |_| {
            let volume = volume.clone();
            let resolutions = (*choices).clone();
            let is_resolving = is_resolving.clone();
            let error = error.clone();
            let on_resolved = on_resolved.clone();

            wasm_bindgen_futures::spawn_local(async move {
                is_resolving.set(true);
                error.set(String::new());

                let author_name = LocalStorage::get::<String>("author_name").ok();
                let author_email = LocalStorage::get::<String>("author_email").ok();
                let payload = ResolveConflictRequest {
                    resolutions,
                    author_name,
                    author_email,
                };

                let url = format!("/api/git/{}/resolve", volume);
                let resp = match Request::post(&url).json(&payload) {
                    Ok(req) => req.send().await,
                    Err(e) => {
                        is_resolving.set(false);
                        error.set(format!("Failed to build request: {}", e));
                        return;
                    }
                };

                is_resolving.set(false);
                match resp {
                    Ok(r) if r.status() == 401 => {
                        let _ = gloo_utils::window().location().set_href("/login");
                    }
                    Ok(r) if r.ok() => match r.json::<ResolveConflictResponse>().await {
                        Ok(data) => {
                            on_resolved.emit(data.resolved_files);
                        }
                        Err(e) => {
                            error.set(format!("Invalid response from server: {}", e));
                        }
                    },
                    Ok(r) => {
                        let text = r.text().await.unwrap_or_default();
                        error.set(if text.is_empty() {
                            format!("Failed to resolve conflicts (status {})", r.status())
                        } else {
                            text
                        });
                    }
                    Err(e) => {
                        error.set(format!("Network error: {}", e));
                    }
                }
            });
        })
    };

    html! {
        <div class="modal-overlay" role="dialog" aria-modal="true" aria-labelledby="conflict-modal-title">
            <div class="modal-content conflict-modal">
                <div class="modal-header">
                    <h2 id="conflict-modal-title">{"Sync Conflict Detected"}</h2>
                    <button class="close-btn" onclick={let on_close = props.on_close.clone(); move |_| on_close.emit(())} aria-label="Close">{"×"}</button>
                </div>

                <div class="conflict-error-banner">
                    { &props.message }
                </div>

                if !error.is_empty() {
                    <div class="error-message">{ &*error }</div>
                }

                <div class="conflict-list">
                    { for props.conflicts.iter().map(|c| {
                        let path = c.path.clone();
                        let current_choice = choices.get(&path).cloned().unwrap_or(ConflictResolution::Ours);
                        let select_ours = {
                            let on_select = on_select.clone();
                            let p = path.clone();
                            Callback::from(move |_| on_select.emit((p.clone(), ConflictResolution::Ours)))
                        };
                        let select_theirs = {
                            let on_select = on_select.clone();
                            let p = path.clone();
                            Callback::from(move |_| on_select.emit((p.clone(), ConflictResolution::Theirs)))
                        };

                        html! {
                            <div class="conflict-item">
                                <div class="conflict-item-header">
                                    <span class="conflict-file-path">{ &c.path }</span>
                                    <div class="conflict-choice-group">
                                        <button
                                            class={classes!("btn", if current_choice == ConflictResolution::Ours { "btn-primary" } else { "" })}
                                            onclick={select_ours}
                                            disabled={*is_resolving}
                                        >
                                            {"Prefer Local"}
                                        </button>
                                        <button
                                            class={classes!("btn", if current_choice == ConflictResolution::Theirs { "btn-primary" } else { "" })}
                                            onclick={select_theirs}
                                            disabled={*is_resolving}
                                        >
                                            {"Prefer Remote"}
                                        </button>
                                    </div>
                                </div>
                                <pre class="conflict-diff">
                                    { for c.diff.lines().map(|line| {
                                        let cls = if line.starts_with('+') && !line.starts_with("+++") {
                                            "diff-add"
                                        } else if line.starts_with('-') && !line.starts_with("---") {
                                            "diff-del"
                                        } else if line.starts_with("@@") {
                                            "diff-hunk"
                                        } else {
                                            ""
                                        };
                                        html! { <span class={classes!("diff-line", cls)}>{ format!("{}\n", line) }</span> }
                                    })}
                                </pre>
                            </div>
                        }
                    })}
                </div>

                <div class="modal-actions">
                    <button
                        class="btn btn-primary"
                        onclick={on_apply}
                        disabled={*is_resolving || props.conflicts.is_empty()}
                    >
                        { if *is_resolving { "Merging..." } else { "Execute Merge & Open File" } }
                    </button>
                    <button
                        class="btn"
                        onclick={let on_close = props.on_close.clone(); move |_| on_close.emit(())}
                        disabled={*is_resolving}
                    >
                        {"Dismiss"}
                    </button>
                </div>
            </div>
        </div>
    }
}
