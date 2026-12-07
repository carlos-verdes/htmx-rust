use htmx_rust::Html;
use maud::{DOCTYPE, Markup, html};

pub fn document(title: &str, main: Markup) -> Html {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
            }
            body {
                main { (main) }
            }
        }
    }
    .into()
}
