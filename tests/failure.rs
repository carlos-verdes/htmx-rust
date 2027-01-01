mod clinic_failure_page;
mod status_of_each_kind;

use std::{io, sync::Arc, time::Duration};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE, request::Parts},
    response::Response,
};
use clinic_failure_page::{ClinicFailurePage, in_the_failure_page};
use htmx_rust::{
    Answer, Failure, FailurePage, Get, Html, Outlet, Related, Resource, ResourceUrl, UrlPattern,
    UrlRoutes, View,
    actionable_error::{Error, ErrorKind, ErrorStatus},
};
use proptest::{prelude::*, sample::select};
use status_of_each_kind::STATUS_OF_EACH_KIND;
use tower::ServiceExt;

const DOCTOR_THE_CLINIC_FINDS: u64 = 7;
const DOCTOR_THE_CLINIC_FAILS_TO_FIND: u64 = 99;

#[derive(Clone)]
struct Clinic {
    error_of_the_doctor_it_fails_to_find: Arc<dyn Fn() -> Error + Send + Sync>,
}

impl Clinic {
    fn that_fails_to_find_a_doctor_with(error: impl Fn() -> Error + Send + Sync + 'static) -> Self {
        Self {
            error_of_the_doctor_it_fails_to_find: Arc::new(error),
        }
    }

    fn find_doctor(&self, doctor: u64) -> Result<Doctor, Error> {
        if doctor == DOCTOR_THE_CLINIC_FAILS_TO_FIND {
            return Err((self.error_of_the_doctor_it_fails_to_find)());
        }
        Ok(Doctor { doctor })
    }
}

struct DoctorUrl {
    doctor: u64,
}

impl ResourceUrl for DoctorUrl {
    type Parameters = (u64,);

    const URL_PATTERN: UrlPattern<(u64,)> = UrlPattern::ROOT.segment("doctors").parameter::<u64>();

    fn from_parameters((doctor,): (u64,)) -> Self {
        Self { doctor }
    }

    fn parameters(&self) -> (&u64,) {
        (&self.doctor,)
    }
}

impl Get for DoctorUrl {
    type State = Clinic;
    type Resource = Doctor;
    type View = DoctorView;

    async fn get(self, _request: &Parts, clinic: &Clinic) -> Result<Doctor, Failure> {
        Ok(clinic.find_doctor(self.doctor)?)
    }

    fn present(doctor: Doctor) -> Answer<DoctorView> {
        Answer::ok(DoctorView(doctor))
    }
}

struct Doctor {
    doctor: u64,
}

impl Related for Doctor {}

impl Resource for Doctor {
    type CanonicalUrl = DoctorUrl;

    fn canonical_url(&self) -> DoctorUrl {
        DoctorUrl {
            doctor: self.doctor,
        }
    }
}

struct DoctorView(Doctor);

impl View for DoctorView {
    fn title(&self) -> String {
        format!("Doctor {}", self.0.doctor)
    }

    fn draw(&self, _outlet: &Outlet) -> Html {
        Html::trusted(format!("<h1>Doctor {}</h1>", self.0.doctor))
    }
}

fn app_of_the_clinic_with(failure_page: impl FailurePage, clinic: Clinic) -> Router {
    UrlRoutes::new(failure_page)
        .route_get_to::<DoctorUrl>()
        .router()
        .unwrap()
        .with_state(clinic)
}

fn app_of(clinic: Clinic) -> Router {
    app_of_the_clinic_with(ClinicFailurePage, clinic)
}

async fn answer_to_get(app: &Router, doctor: u64) -> Response {
    let request = Request::get(format!("/doctors/{doctor}"))
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(request).await.unwrap()
}

async fn html_of(answer: Response) -> String {
    let body = to_bytes(answer.into_body(), usize::MAX).await.unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

async fn status_and_html_answered_for_the_doctor_it_fails_to_find(
    clinic: Clinic,
) -> (StatusCode, String) {
    let answer = answer_to_get(&app_of(clinic), DOCTOR_THE_CLINIC_FAILS_TO_FIND).await;
    (answer.status(), html_of(answer).await)
}

#[tokio::test]
async fn a_use_case_that_fails_answers_the_status_of_the_kind_of_its_error() {
    for (kind, status_of_the_kind) in STATUS_OF_EACH_KIND {
        let clinic =
            Clinic::that_fails_to_find_a_doctor_with(move || Error::new(kind, "it failed"));

        let (status, _) = status_and_html_answered_for_the_doctor_it_fails_to_find(clinic).await;

        assert_eq!(status, status_of_the_kind, "{kind}");
    }
}

#[test]
fn a_failure_gives_the_status_of_the_kind_of_its_error() {
    for (kind, status_of_the_kind) in STATUS_OF_EACH_KIND {
        let failure = Failure::from(Error::new(kind, "it failed"));

        assert_eq!(failure.status_code(), status_of_the_kind, "{kind}");
    }
}

#[test]
fn a_failure_gives_the_kind_of_its_error_and_whether_and_when_to_retry() {
    let in_a_minute = Duration::from_secs(60);
    let closed_for_a_minute =
        Failure::from(Error::unavailable("the clinic is closed").with_retry_after(in_a_minute));
    let closed_after_every_retry =
        Failure::from(Error::unavailable("the clinic is closed").mark_retry_exhausted());
    let doctor_not_found = Failure::from(Error::not_found("the doctor was not found"));

    assert_eq!(closed_for_a_minute.kind(), ErrorKind::Unavailable);
    assert_eq!(
        closed_for_a_minute.error_status(),
        ErrorStatus::Temporary {
            retry_after: Some(in_a_minute)
        }
    );
    assert_eq!(
        closed_after_every_retry.error_status(),
        ErrorStatus::RetryExhausted
    );
    assert_eq!(doctor_not_found.kind(), ErrorKind::NotFound);
    assert_eq!(doctor_not_found.error_status(), ErrorStatus::Permanent);
}

#[test]
fn a_failure_prints_nothing_its_error_holds_for_a_developer_with_display_or_with_debug() {
    let failure = Failure::from(
        Error::internal("the table of doctors has no such row")
            .with_operation("select_doctor")
            .with_context("host", "db-1.internal")
            .with_source(io::Error::other("connection reset by peer")),
    );

    let displayed = failure.to_string();
    let debugged = format!("{failure:?} {failure:#?}");

    assert_eq!(displayed, "Internal server error");
    assert!(debugged.contains("Internal server error"), "{debugged}");
    for known_only_to_a_developer in [
        "the table of doctors has no such row",
        "select_doctor",
        "db-1.internal",
        "connection reset by peer",
        file!(),
    ] {
        assert!(!debugged.contains(known_only_to_a_developer), "{debugged}");
    }
}

#[tokio::test]
async fn a_failure_is_drawn_by_its_view_in_the_outlet_of_the_failure_page_under_its_title() {
    let clinic =
        Clinic::that_fails_to_find_a_doctor_with(|| Error::not_found("the doctor was not found"));

    let answer = answer_to_get(&app_of(clinic), DOCTOR_THE_CLINIC_FAILS_TO_FIND).await;

    assert_eq!(answer.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        answer.headers().get(CONTENT_TYPE).unwrap(),
        "text/html; charset=utf-8"
    );
    assert_eq!(
        html_of(answer).await,
        in_the_failure_page("Not Found", "<p>the doctor was not found</p>")
    );
}

#[cfg(feature = "maud")]
#[tokio::test]
async fn a_view_drawn_with_maud_shows_what_a_failure_displays_as_text() {
    let clinic = Clinic::that_fails_to_find_a_doctor_with(|| {
        Error::not_found("no doctor <b>\"Ada\"</b> & 'Bo'")
    });

    let (_, html) = status_and_html_answered_for_the_doctor_it_fails_to_find(clinic).await;

    assert_eq!(
        html,
        in_the_failure_page(
            "Not Found",
            "<p>no doctor &lt;b&gt;&quot;Ada&quot;&lt;/b&gt; &amp; 'Bo'</p>"
        )
    );
}

#[tokio::test]
async fn a_use_case_that_does_not_fail_is_answered_200_with_what_its_view_draws_alone() {
    let clinic = Clinic::that_fails_to_find_a_doctor_with(|| Error::internal("it failed"));

    let answer = answer_to_get(&app_of(clinic), DOCTOR_THE_CLINIC_FINDS).await;

    assert_eq!(answer.status(), StatusCode::OK);
    assert_eq!(
        html_of(answer).await,
        format!("<h1>Doctor {DOCTOR_THE_CLINIC_FINDS}</h1>")
    );
}

#[tokio::test]
async fn the_answer_to_an_internal_error_holds_none_of_its_message_context_operation_or_source() {
    let clinic = Clinic::that_fails_to_find_a_doctor_with(|| {
        Error::internal("the table of doctors has no such row")
            .with_operation("select_doctor")
            .with_context("host", "db-1.internal")
            .with_source(io::Error::other("connection reset by peer"))
    });

    let answer = answer_to_get(&app_of(clinic), DOCTOR_THE_CLINIC_FAILS_TO_FIND).await;

    assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let headers = format!("{:?}", answer.headers());
    let html = html_of(answer).await;
    assert_eq!(
        html,
        in_the_failure_page("Internal Error", "<p>Internal server error</p>")
    );
    for known_only_to_a_developer in [
        "the table of doctors has no such row",
        "select_doctor",
        "db-1.internal",
        "connection reset by peer",
    ] {
        assert!(!html.contains(known_only_to_a_developer), "{html}");
        assert!(!headers.contains(known_only_to_a_developer), "{headers}");
    }
}

struct FailurePageThatDrawsNoFailure;

impl FailurePage for FailurePageThatDrawsNoFailure {
    type FailureView = <ClinicFailurePage as FailurePage>::FailureView;

    fn view_of(&self, failure: Failure) -> Self::FailureView {
        ClinicFailurePage.view_of(failure)
    }

    fn draw_document(&self, _outlet: &Outlet) -> Html {
        Html::trusted("<html><body><main>Something went wrong</main></body></html>")
    }
}

#[tokio::test]
async fn a_failure_page_whose_document_does_not_hold_what_the_view_of_the_failure_drew_answers_500()
{
    let clinic =
        Clinic::that_fails_to_find_a_doctor_with(|| Error::not_found("the doctor was not found"));
    let app = app_of_the_clinic_with(FailurePageThatDrawsNoFailure, clinic);

    let answer = answer_to_get(&app, DOCTOR_THE_CLINIC_FAILS_TO_FIND).await;

    assert_eq!(answer.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(html_of(answer).await, "");
}

fn html_answered_for_the_doctor_it_fails_to_find_with(kind: ErrorKind, message: &str) -> String {
    let message = message.to_owned();
    let clinic =
        Clinic::that_fails_to_find_a_doctor_with(move || Error::new(kind, message.clone()));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let (_, html) = runtime.block_on(status_and_html_answered_for_the_doctor_it_fails_to_find(
        clinic,
    ));
    html
}

const A_MESSAGE_WITH_WHAT_HTML_READS_AS_MARKUP: &str = "[a-z]{12,24}[a-z <>&\"']{0,24}";
const A_MESSAGE_THAT_HTML_READS_AS_TEXT: &str = "[a-z]{12,24}[a-z ]{0,24}";

fn a_kind() -> impl Strategy<Value = ErrorKind> {
    select(STATUS_OF_EACH_KIND.map(|(kind, _)| kind).to_vec())
}

proptest! {
    #[test]
    fn a_failure_displays_what_its_error_displays_as_it_was_written_whatever_its_kind_and_its_message(
        kind in a_kind(),
        message in A_MESSAGE_WITH_WHAT_HTML_READS_AS_MARKUP,
    ) {
        let displayed_by_the_error = Error::new(kind, message.clone()).to_string();

        let failure = Failure::from(Error::new(kind, message));

        prop_assert_eq!(failure.to_string(), displayed_by_the_error);
    }

    #[test]
    fn what_a_failure_displays_is_drawn_whatever_its_kind_and_its_message(
        kind in a_kind(),
        message in A_MESSAGE_THAT_HTML_READS_AS_TEXT,
    ) {
        let displayed = Failure::from(Error::new(kind, message.clone())).to_string();

        let html = html_answered_for_the_doctor_it_fails_to_find_with(kind, &message);

        prop_assert_eq!(html, in_the_failure_page(&kind.to_string(), &format!("<p>{displayed}</p>")));
    }

    #[test]
    fn the_message_of_an_internal_error_is_not_drawn_whatever_the_message(
        message in A_MESSAGE_THAT_HTML_READS_AS_TEXT,
    ) {
        let html = html_answered_for_the_doctor_it_fails_to_find_with(ErrorKind::Internal, &message);

        prop_assert!(!html.contains(&message), "{}", html);
    }
}
