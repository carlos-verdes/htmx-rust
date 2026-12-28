use htmx_rust::{Failure, FailurePage, Html, Outlet, View};

pub struct ClinicFailurePage;

pub fn in_the_failure_page(title: &str, failure_drawn: &str) -> String {
    format!(
        "<html><head><title>{title}</title></head><body><header>Seaside</header>\
         <main>{failure_drawn}</main></body></html>"
    )
}

impl FailurePage for ClinicFailurePage {
    type FailureView = FailureView;

    fn view_of(&self, failure: Failure) -> FailureView {
        FailureView(failure)
    }

    fn draw_document(&self, outlet: &Outlet) -> Html {
        Html::trusted(in_the_failure_page(
            outlet.title_of_innermost_view(),
            outlet.drawn_inside().map_or("", Html::as_str),
        ))
    }
}

pub fn escaped_for_html(text: &str) -> String {
    text.chars()
        .map(|character| match character {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            '\'' => "&#39;".to_owned(),
            any_other => any_other.to_string(),
        })
        .collect()
}

pub struct FailureView(Failure);

impl View for FailureView {
    fn title(&self) -> String {
        self.0.error().kind().to_string()
    }

    fn draw(&self, _outlet: &Outlet) -> Html {
        Html::trusted(format!(
            "<p>{}</p>",
            escaped_for_html(&self.0.error().to_string())
        ))
    }
}
