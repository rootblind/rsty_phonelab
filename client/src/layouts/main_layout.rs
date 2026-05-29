use crate::components::{footer::Footer, navbar::Navbar};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct LayoutProps {
    pub children: Html,
}

#[component]
pub fn MainLayout(props: &LayoutProps) -> Html {
    html! {
        <div>
            <Navbar />
            <main>{props.children.clone()}</main>
            <Footer />
        </div>
    }
}
