use crate::routers::mainrouter::*;
use yew::{Html, component, html};
use yew_router::prelude::*;
#[component]
pub fn NotFound404() -> Html {
    html! {
        <div class="min-h-screen max-w-6xl mx-auto px-4 py-8">
            <div class="bg-error/10 border border-error/30 rounded-lg shadow-md">
                <div class="flex flex-col md:flex-row items-center p-6">
                    <div class="flex-1 text-center md:text-left">
                        <h3 class="text-xl font-bold mb-2">{"404 — Page Not Found"}</h3>
                        <p class="text-base-content mb-1">
                        {"The page you're looking for doesn't exist or has been moved."}
                        </p>
                        <p class="text-sm text-base-content/70">
                        {"Check the URL or go back to the homepage."}
                        </p>
                        <Link<Route> to={Route::Homepage}>
                            <button class="btn btn-error btn-sm mt-4">
                                {"Return Home"}
                            </button>
                        </Link<Route>>
                    </div>
                </div>
            </div>
        </div>
    }
}
