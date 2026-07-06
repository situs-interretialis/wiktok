use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        Hero {}
    }
}

#[component]
pub fn Hero() -> Element {
    rsx! {
        div { "header",
            h1{"WikTok!"}
        }
        div{
            class: "container, scroll-smooth",
            for i in 0..10 {
                Aritcle {
                    title: "Title #{i}" ,
                    content: "content"
                }
            }
            div{"placeholder"}
        }
        div { class: "footer" ,
            h1{"WikTok!"}
        }
    }
}

#[component]
pub fn Aritcle(title: String, content: String) -> Element {
    rsx! {
        section {
            h2 { "{title}"}
            p { "{content}"}
        }
    }
}
