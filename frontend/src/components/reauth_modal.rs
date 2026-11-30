use gloo_net::http::Request;
use serde::Serialize;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Serialize)]
struct ReauthPayload {
    username: String,
    password: String,
    stay_signed_in: bool,
}

#[derive(Properties, PartialEq)]
pub struct ReauthModalProps {
    pub is_open: bool,
    pub on_close: Callback<()>,
    pub on_authenticated: Callback<()>,
}

#[function_component(ReauthModal)]
pub fn reauth_modal(props: &ReauthModalProps) -> Html {
    let username = use_state(String::new);
    let password = use_state(String::new);
    let stay_signed_in = use_state(|| true);
    let error = use_state(|| Option::<String>::None);
    let is_submitting = use_state(|| false);

    if !props.is_open {
        return html! {};
    }

    let on_username = {
        let username = username.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            username.set(input.value());
        })
    };

    let on_password = {
        let password = password.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            password.set(input.value());
        })
    };

    let on_stay = {
        let stay_signed_in = stay_signed_in.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            stay_signed_in.set(input.checked());
        })
    };

    let on_submit = {
        let username = username.clone();
        let password = password.clone();
        let stay_signed_in = stay_signed_in.clone();
        let error = error.clone();
        let is_submitting = is_submitting.clone();
        let on_authenticated = props.on_authenticated.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if *is_submitting {
                return;
            }
            let u = (*username).clone();
            let p = (*password).clone();
            let stay = *stay_signed_in;
            let error = error.clone();
            let is_submitting = is_submitting.clone();
            let on_authenticated = on_authenticated.clone();

            is_submitting.set(true);
            error.set(None);

            wasm_bindgen_futures::spawn_local(async move {
                let payload = ReauthPayload {
                    username: u,
                    password: p,
                    stay_signed_in: stay,
                };
                match Request::post("/api/login").json(&payload) {
                    Ok(req) => match req.send().await {
                        Ok(resp) if resp.ok() => {
                            is_submitting.set(false);
                            on_authenticated.emit(());
                        }
                        Ok(_) => {
                            is_submitting.set(false);
                            error.set(Some("Invalid credentials. Please try again.".to_string()));
                        }
                        Err(err) => {
                            is_submitting.set(false);
                            error.set(Some(format!("Network error: {}", err)));
                        }
                    },
                    Err(err) => {
                        is_submitting.set(false);
                        error.set(Some(format!("Request error: {}", err)));
                    }
                }
            });
        })
    };

    let on_close = props.on_close.clone();

    html! {
        <div class="modal-overlay" role="dialog" aria-modal="true" aria-labelledby="reauth-title">
            <div class="modal" style="max-width: 420px; height: auto;">
                <div class="modal-header">
                    <h2 id="reauth-title">{ "Session Expired" }</h2>
                    <button class="btn-icon btn-icon-touch" type="button" onclick={move |_| on_close.emit(())} aria-label="Close">
                        { "✕" }
                    </button>
                </div>
                <p class="text-muted mb-3" style="margin-top: 0;">
                    { "Sign in to save your changes. Your draft is safely preserved." }
                </p>
                if let Some(err) = &*error {
                    <div class="inline-banner inline-banner--error mb-3" role="alert">
                        <div class="inline-banner-body">{ err }</div>
                    </div>
                }
                <form onsubmit={on_submit}>
                    <div class="form-group">
                        <label for="reauth-username">{ "Username" }</label>
                        <input
                            id="reauth-username"
                            type="text"
                            autocomplete="username"
                            value={(*username).clone()}
                            oninput={on_username}
                            required=true
                        />
                    </div>
                    <div class="form-group">
                        <label for="reauth-password">{ "Password" }</label>
                        <input
                            id="reauth-password"
                            type="password"
                            autocomplete="current-password"
                            value={(*password).clone()}
                            oninput={on_password}
                            required=true
                        />
                    </div>
                    <label class="flex items-center gap-2 mb-4 cursor-pointer" style="font-size: 14px;">
                        <input type="checkbox" checked={*stay_signed_in} onchange={on_stay} />
                        <span>{ "Stay signed in on this device" }</span>
                    </label>
                    <div class="modal-footer">
                        <button
                            class="btn btn-primary btn-block"
                            type="submit"
                            disabled={*is_submitting}
                            style="min-height: 44px;"
                        >
                            { if *is_submitting { "Signing in..." } else { "Sign In & Retry Save" } }
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
