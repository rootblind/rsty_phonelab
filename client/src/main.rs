use yew::prelude::*;
mod app;
mod components;
mod layouts;
mod pages;
mod routers;

use app::App;
#[component]
fn Root() -> Html {
    html! {
        <div>
            <App />
        </div>
    }
}

fn main() {
    yew::Renderer::<Root>::new().render();
}
