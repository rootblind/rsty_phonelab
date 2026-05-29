use chrono::{Datelike, Utc};
use yew::prelude::*;

#[function_component]
pub fn Footer() -> Html {
    let current_date = Utc::now();
    let year = current_date.year();
    let month = current_date.month();
    let day = current_date.day();

    let footer_text = format!(
        "© {}-{}-{} rootblind. All rights reserved.",
        day, month, year
    );

    html! {
        <footer class="bg-base-200 border-t border-base-content/10 mt-10">
            <div class="max-w-7xl mx-auto p-4">
                <div class="flex flex-col md:flex-row items-center justify-between gap-4">

                    <p class="text-sm opacity-75">
                        { footer_text }
                    </p>

                    <div class="flex gap-4 text-sm">
                        <a
                            href="https://github.com/rootblind/"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="hover:underline"
                        >
                            { "GitHub" }
                        </a>
                    </div>

                </div>
            </div>
        </footer>
    }
}
