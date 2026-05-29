use js_sys::wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Request, RequestInit, Response};
use yew::prelude::*;
#[component]
pub fn EncryptPage() -> Html {
    let input_ref = use_node_ref();
    let onclick = {
        let input_ref = input_ref.clone();
        Callback::from(move |_| {
            if let Some(input) = input_ref.cast::<web_sys::HtmlInputElement>() {
                input.click();
            }
        })
    };
    let onchange = Callback::from(|e: Event| {
        let input: web_sys::HtmlInputElement = e.target_unchecked_into();
        if let Some(files) = input.files() {
            if let Some(file) = files.get(0) {
                spawn_local(async move {
                    let opts = RequestInit::new();
                    opts.set_method("POST");
                    opts.set_body(&file);
                    let request = Request::new_with_str_and_init(
                        "http://localhost:8000/encrypt/process",
                        &opts,
                    )
                    .unwrap();

                    let window = web_sys::window().unwrap();
                    let response =
                        wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
                            .await;

                    match response {
                        Ok(resp_val) => {
                            let response: Response = resp_val.dyn_into().unwrap();

                            let window = web_sys::window().unwrap();
                            let blob_promise = response.blob().unwrap();

                            let blob_future = wasm_bindgen_futures::JsFuture::from(blob_promise);

                            let file_future = async move {
                                match blob_future.await {
                                    Ok(blob_val) => {
                                        let blob = web_sys::Blob::from(blob_val);

                                        let url = web_sys::Url::create_object_url_with_blob(&blob)
                                            .unwrap();

                                        let document = window.document().unwrap();
                                        let a = document.create_element("a").unwrap();

                                        a.set_attribute("href", &url).unwrap();
                                        a.set_attribute("download", &file.name()).unwrap();

                                        document.body().unwrap().append_child(&a).unwrap();
                                        let _ =
                                            a.dyn_ref::<web_sys::HtmlElement>().unwrap().click();

                                        web_sys::Url::revoke_object_url(&url).unwrap();
                                    }
                                    Err(err) => {
                                        web_sys::console::log_1(&err);
                                    }
                                }
                            };

                            wasm_bindgen_futures::spawn_local(file_future);
                        }
                        Err(err) => {
                            web_sys::console::log_1(&err);
                        }
                    }
                });
            }
        }
    });
    html! {
        <div>
            <div class="flex flex-col gap-4 item-start">
                <input ref={input_ref} type="file" class="hidden" onchange={onchange} />
                <button class="btn btn-primary w-fit" {onclick}>
                    { "Choose file" }
                </button>
            </div>
        </div>
    }
}
