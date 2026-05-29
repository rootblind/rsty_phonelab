use yew::{Html, component, html};

#[component]
pub fn Homepage() -> Html {
    html! {
        <div class="min-h-screen bg-base-200 flex flex-col items-center justify-center">
            <div class="w-full max-w-3xl bg-base-100 rounded-2xl shadow-lg p-10 text-center">
                <h1 class="text-4xl md:text-5xl font-bold mb-4">
                    {"Welcome"}
                </h1>
                <div class="flex flex-col items-center gap-4">
                    <p>{"To RSTY PHONELAB"}</p>
                </div>
                <div class="px-20 py-10 text-left">
                    <p>{"RSTY PHONELAB is a rust fullstack application used as a client to use the distributed system made up of old Android phones."}</p>
                    <p>
                        {"As a homelab-type project, old Android phones were set up with Termux and used as Linux servers "}
                        {"to perform pre-defined distributed tasks."}
                    </p>
                </div>
                <p class="text-2xl">{"Technologies involved"}</p>
                <ul class="px-20 list-disc list-inside py-10 text-left">
                    <li>{"Rocket for both client's and workers backend."}</li>
                    <li>{"Yew for frontend with tailwindcss and daisyui styling"}</li>
                    <li>{"No database."}</li>
                </ul>
                <p class="text-gray-500 mb-4">{"Use the navigation bar in order to perform tasks inside the phone network."}</p>
            </div>
        </div>
    }
}
