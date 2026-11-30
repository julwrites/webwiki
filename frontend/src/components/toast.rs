use crate::components::icons::{IconAlertCircle, IconCheck};
use yew::prelude::*;

#[derive(Clone, PartialEq, Debug)]
#[allow(dead_code)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, PartialEq, Debug)]
pub struct ToastMessage {
    pub id: u32,
    pub text: String,
    pub kind: ToastKind,
}

#[derive(Clone, PartialEq)]
pub struct ToastTrigger(pub Callback<(String, ToastKind)>);

impl ToastTrigger {
    pub fn success(&self, msg: impl Into<String>) {
        self.0.emit((msg.into(), ToastKind::Success));
    }
    pub fn error(&self, msg: impl Into<String>) {
        self.0.emit((msg.into(), ToastKind::Error));
    }
    #[allow(dead_code)]
    pub fn info(&self, msg: impl Into<String>) {
        self.0.emit((msg.into(), ToastKind::Info));
    }
}

#[derive(Properties, PartialEq)]
pub struct ToastStackProps {
    pub toasts: Vec<ToastMessage>,
}

#[function_component(ToastStack)]
pub fn toast_stack(props: &ToastStackProps) -> Html {
    if props.toasts.is_empty() {
        return html! {};
    }

    html! {
        <div class="toast-stack" role="status" aria-live="polite" aria-atomic="true">
            { for props.toasts.iter().map(|t| {
                let kind_class = match t.kind {
                    ToastKind::Success => "toast--success",
                    ToastKind::Error => "toast--error",
                    ToastKind::Info => "toast--info",
                };
                html! {
                    <div key={t.id} class={classes!("toast", kind_class)}>
                        { match t.kind {
                            ToastKind::Success => html! { <IconCheck size={16} /> },
                            ToastKind::Error => html! { <IconAlertCircle size={16} /> },
                            ToastKind::Info => html! {},
                        }}
                        <span>{ &t.text }</span>
                    </div>
                }
            })}
        </div>
    }
}
