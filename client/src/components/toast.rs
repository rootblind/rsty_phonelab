use yew::{Html, component, html};

#[component]
pub fn Toast() -> Html {
    html! {
        <div class="toast toast-top toast-end">
            <div class="alert alert-success">
                <span>{ "Operation successful" }</span>
            </div>
        </div>
    }
}
