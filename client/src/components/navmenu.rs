use crate::routers::mainrouter::*;
use yew::prelude::*;
use yew::{Callback, Html, component, html};
use yew_router::prelude::*;

#[derive(Properties, PartialEq)]
pub struct NavmenuProps {
    pub on_close: Callback<()>,
}

#[component]
pub fn Navmenu(props: &NavmenuProps) -> Html {
    let on_click = {
        let on_close = props.on_close.clone();
        Callback::from(move |_| {
            on_close.emit(());
        })
    };
    html! {
        <div
            class=
                "absolute
                top-16
                left-2
                z-40
                w-64
                bg-secondary
                rounded-box
                shadow-2xl
                p-2"
        >
            <ul class="menu rounded-box w-56">
                <li onclick={on_click}>
                    <Link<Route> to={Route::EncryptPage}>
                        {"Encryptor"}
                    </Link<Route>>
                </li>
            </ul>
        </div>
    }
}
