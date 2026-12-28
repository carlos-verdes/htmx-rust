use htmx_rust::{Failure, FailurePage, Html, Outlet, View};
use maud::html;

use crate::layout::document;

pub struct ClinicFailurePage {
    pub clinic_name: &'static str,
}

impl FailurePage for ClinicFailurePage {
    type FailureView = FailureView;

    fn view_of(&self, failure: Failure) -> FailureView {
        FailureView(failure)
    }

    fn draw_document(&self, outlet: &Outlet) -> Html {
        document(
            outlet.title_of_innermost_view(),
            html! { strong { (self.clinic_name) } },
            html! {
                @if let Some(failure_drawn) = outlet.drawn_inside() {
                    (failure_drawn)
                }
            },
        )
        .into()
    }
}

pub struct FailureView(Failure);

impl View for FailureView {
    fn title(&self) -> String {
        self.0.error().kind().to_string()
    }

    fn draw(&self, _outlet: &Outlet) -> Html {
        let error = self.0.error();
        html! {
            h1 { (error.kind()) }
            p { (error) }
        }
        .into()
    }
}
