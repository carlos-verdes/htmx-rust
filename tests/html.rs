#![allow(clippy::disallowed_macros)]

use htmx_rust::Html;

#[test]
fn a_trusted_string_is_kept_as_it_is() {
    let markup = "<b>tea & milk</b>";

    let html = Html::trusted(markup);

    assert_eq!(html.as_str(), markup);
}

#[cfg(feature = "maud")]
#[test]
fn maud_escapes_text_and_keeps_html_as_it_is() {
    let outlet = Html::trusted("<b>tea</b>");

    let page: Html = maud::html! { p { "1 < 2" } (outlet) }.into();

    assert_eq!(page.as_str(), "<p>1 &lt; 2</p><b>tea</b>");
}
