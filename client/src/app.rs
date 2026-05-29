use crate::routers::mainrouter::*;
use yew::{Html, component, html};
use yew_router::prelude::*;

#[component]
pub fn App() -> Html {
    html! {
        <div>
            <div className="relative h-full w-full bg-slate-950">
                <div className="pointer-events-none absolute bottom-0 left-[-20%] right-0 top-[-10%] h-[500px] w-[500px] rounded-full bg-[radial-gradient(circle_farthest-side,rgba(255, 0, 183, 0.64),rgba(255,255,255,0))]" />
            </div>
            <BrowserRouter>
                <Switch<Route> render={switch} />
            </BrowserRouter>
        </div>
    }
}
