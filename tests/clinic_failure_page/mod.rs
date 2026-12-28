use htmx_rust::{Failure, FailurePage, Html, Outlet, View};

pub struct ClinicFailurePage;

impl FailurePage for ClinicFailurePage {
    type FailureView = FailureView;

    fn view_of(&self, failure: Failure) -> FailureView {
        FailureView(failure)
    }

    fn draw_document(&self, outlet: &Outlet) -> Html {
        Html::trusted(format!(
            "<html><head><title>{}</title></head><body><header>Seaside</header><main>{}</main></body></html>",
            outlet.title_of_innermost_view(),
            outlet.drawn_inside().map_or("", Html::as_str)
        ))
    }
}

pub struct FailureView(Failure);

impl View for FailureView {
    fn title(&self) -> String {
        self.0.error().kind().to_string()
    }

    fn draw(&self, _outlet: &Outlet) -> Html {
        Html::trusted(format!("<p>{}</p>", self.0.error()))
    }
}
