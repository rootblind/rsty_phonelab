use crate::layouts::main_layout::*;
use crate::pages::{encrypt_page::EncryptPage, homepage::Homepage, notfound404::NotFound404};
use yew::{Html, html};
use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Homepage,
    #[at("/encryptor")]
    EncryptPage,

    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(routes: Route) -> Html {
    match routes {
        Route::Homepage => html! {<MainLayout> <Homepage /> </MainLayout>},
        Route::EncryptPage => html! {<MainLayout> <EncryptPage /> </MainLayout>},

        Route::NotFound => html! {<NotFound404 />},
    }
}
