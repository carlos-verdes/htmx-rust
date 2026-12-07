use std::fmt::Display;

use htmx_rust::Html;
use maud::html;

pub fn title_and_canonical_link(title: &str, canonical_url: impl Display) -> Html {
    html! {
        title { (title) }
        link rel="canonical" href=(canonical_url);
    }
    .into()
}
