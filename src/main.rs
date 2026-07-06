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
    // Anzahl der Artikel, die aktuell gerendert werden.
    let mut article_count = use_signal(|| 10usize);

    // Verhindert, dass bei mehreren Scroll-Events am selben unteren Ende
    // direkt viele neue Artikel auf einmal angefügt werden.
    let mut last_loaded_scroll_height = use_signal(|| 0i32);

    let visible_articles = article_count();

    rsx! {
        div { class: "header",
            h1 { "WikTok!" }
        }

        div {
            class: "container scroll-smooth",
            onscroll: move |event| {
                let scroll = event.data();

                let scroll_height = scroll.scroll_height();
                let client_height = scroll.client_height() as f64;
                let scroll_top = scroll.scroll_top();

                // Kleine Toleranz, weil Scrollwerte je nach Browser Rundungsfehler haben können.
                let reached_bottom = scroll_top + client_height >= scroll_height as f64 - 5.0;

                if reached_bottom && last_loaded_scroll_height() != scroll_height {
                    last_loaded_scroll_height.set(scroll_height);
                    *article_count.write() += 1;
                }
            },

            for i in 0..visible_articles {
                Article {
                    title: format!("Title #{}", i + 1),
                    content: "content".to_string(),
                }
            }
        }

        div { class: "footer",
            h1 { "WikTok!" }
        }
    }
}

#[component]
pub fn Article(title: String, content: String) -> Element {
    rsx! {
        section {
            h2 { "{title}" }
            p { "{content}" }
        }
    }
}
