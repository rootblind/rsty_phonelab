use crate::components::navmenu::Navmenu;
use crate::routers::mainrouter::*;
use yew::{Callback, Html, component, html, use_state};
use yew_router::prelude::*;

#[component]
pub fn Navbar() -> Html {
    let menu_open = use_state(|| false);
    let close_menu = {
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            menu_open.set(false);
        })
    };
    let on_click = {
        let menu_open = menu_open.clone();
        Callback::from(move |_| {
            menu_open.set(!*menu_open);
        })
    };
    html! {
        <div class="relative">
            <div class="navbar bg-base-100 shadow-sm">
                <div class="flex-none">
                    <button class="btn btn-square btn-ghost" onclick={&on_click}>
                        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" class="inline-block h-5 w-5 stroke-current">
                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"></path>
                        </svg>
                    </button>
                </div>
                <Link<Route> to={Route::Homepage}>
                    <button onclick={&close_menu} class="btn btn-ghost text-xl">{"Home"}</button>
                </Link<Route>>
            </div>
            if *menu_open {
                <Navmenu on_close={
                    let menu_open = menu_open.clone();
                    Callback::from(move |_| {
                        menu_open.set(false);
                    })
                }
                />
            }
        </div>
    }
}
