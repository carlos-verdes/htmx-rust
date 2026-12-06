use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{
        Request, StatusCode,
        header::{CONTENT_TYPE, LOCATION},
        request::Parts,
    },
    response::Response,
};
use htmx_rust::{Answer, Get, Html, ResourceUrl, UrlPath, UrlRoutes, View};
use proptest::prelude::*;
use tower::ServiceExt;

#[derive(Clone)]
struct Clinic {
    name: &'static str,
    doctors_asked_for: Arc<Mutex<Vec<u64>>>,
}

impl Clinic {
    fn seaside() -> Self {
        Self {
            name: "Seaside",
            doctors_asked_for: Arc::default(),
        }
    }

    /// The use case of a doctor's page.
    fn doctor(&self, number: u64) -> Doctor {
        self.doctors_asked_for.lock().unwrap().push(number);
        Doctor { number }
    }

    fn doctors_asked_for(&self) -> Vec<u64> {
        self.doctors_asked_for.lock().unwrap().clone()
    }
}

struct Home {
    clinic: &'static str,
}

struct HomeView(Home);

impl View for HomeView {
    fn draw(&self) -> Html {
        Html::trusted(format!("<h1>{}</h1>", self.0.clinic))
    }
}

struct HomeUrl;

impl ResourceUrl for HomeUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT;

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

impl Get for HomeUrl {
    type State = Clinic;
    type Resource = Home;
    type View = HomeView;

    async fn get(self, _request: &Parts, clinic: &Clinic) -> Home {
        Home {
            clinic: clinic.name,
        }
    }

    fn present(home: Home) -> Answer<HomeView> {
        Answer::ok(HomeView(home))
    }
}

macro_rules! a_url_type_answered_as_the_home_at {
    ($url_type:ident, $path:expr) => {
        struct $url_type;

        impl ResourceUrl for $url_type {
            type Parameters = ();

            const PATH: UrlPath = $path;

            fn from_parameters((): ()) -> Self {
                Self
            }

            fn parameters(&self) {}
        }

        impl Get for $url_type {
            type State = Clinic;
            type Resource = Home;
            type View = HomeView;

            async fn get(self, request: &Parts, clinic: &Clinic) -> Home {
                HomeUrl.get(request, clinic).await
            }

            fn present(home: Home) -> Answer<HomeView> {
                HomeUrl::present(home)
            }
        }
    };
}

a_url_type_answered_as_the_home_at!(SecondHomeUrl, UrlPath::ROOT);
a_url_type_answered_as_the_home_at!(
    NewDoctorUrl,
    UrlPath::ROOT.segment("doctors").segment("new")
);
a_url_type_answered_as_the_home_at!(OpeningHoursUrl, UrlPath::ROOT.segment(":opening-hours"));
a_url_type_answered_as_the_home_at!(EmptySegmentUrl, UrlPath::ROOT.segment(""));
a_url_type_answered_as_the_home_at!(DotSegmentUrl, UrlPath::ROOT.segment("doctors").segment("."));
a_url_type_answered_as_the_home_at!(
    TwoDotsSegmentUrl,
    UrlPath::ROOT
        .segment("doctors")
        .segment("..")
        .segment("reports")
);

struct Doctor {
    number: u64,
}

struct DoctorView(Doctor);

impl View for DoctorView {
    fn draw(&self) -> Html {
        Html::trusted(format!("<h1>Doctor {}</h1>", self.0.number))
    }
}

struct DoctorUrl {
    doctor: u64,
}

impl ResourceUrl for DoctorUrl {
    type Parameters = (u64,);

    const PATH: UrlPath<Self::Parameters> = UrlPath::ROOT.segment("doctors").parameter::<u64>();

    fn from_parameters((doctor,): Self::Parameters) -> Self {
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

    async fn get(self, _request: &Parts, clinic: &Clinic) -> Doctor {
        clinic.doctor(self.doctor)
    }

    fn present(doctor: Doctor) -> Answer<DoctorView> {
        Answer::ok(DoctorView(doctor))
    }
}

struct SurgeonUrl {
    surgeon: u64,
}

impl ResourceUrl for SurgeonUrl {
    type Parameters = (u64,);

    const PATH: UrlPath<Self::Parameters> = UrlPath::ROOT.segment("doctors").parameter::<u64>();

    fn from_parameters((surgeon,): Self::Parameters) -> Self {
        Self { surgeon }
    }

    fn parameters(&self) -> (&u64,) {
        (&self.surgeon,)
    }
}

impl Get for SurgeonUrl {
    type State = Clinic;
    type Resource = Doctor;
    type View = DoctorView;

    async fn get(self, _request: &Parts, clinic: &Clinic) -> Doctor {
        clinic.doctor(self.surgeon)
    }

    fn present(doctor: Doctor) -> Answer<DoctorView> {
        Answer::ok(DoctorView(doctor))
    }
}

fn app_that_answers_a_doctor(clinic: &Clinic) -> Router {
    UrlRoutes::new()
        .route_get_to::<DoctorUrl>()
        .router()
        .unwrap()
        .with_state(clinic.clone())
}

async fn answer_of_get(app: &Router, path: &str) -> Response {
    let request = Request::get(path).body(Body::empty()).unwrap();
    app.clone().oneshot(request).await.unwrap()
}

fn location(response: &Response) -> &str {
    response.headers().get(LOCATION).unwrap().to_str().unwrap()
}

#[tokio::test]
async fn get_at_a_url_answers_200_with_the_html_its_view_draws() {
    let clinic = Clinic::seaside();
    let app = UrlRoutes::new()
        .route_get_to::<HomeUrl>()
        .router()
        .unwrap()
        .with_state(clinic);

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(CONTENT_TYPE).unwrap(),
        "text/html; charset=utf-8"
    );
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(body, "<h1>Seaside</h1>");
}

#[test]
fn two_url_types_that_answer_get_at_one_path_are_an_error_that_names_both_and_their_lines() {
    let first_line = line!() + 1;
    let routes = UrlRoutes::new().route_get_to::<HomeUrl>();
    let second_line = line!() + 1;
    let router = routes.route_get_to::<SecondHomeUrl>().router();

    let error = router.unwrap_err().to_string();

    assert!(
        error.starts_with(&format!(
            "two URL types answer GET at one route, which axum refuses: `get::HomeUrl` at `/` (tests/get.rs:{first_line}:"
        )),
        "{error}"
    );
    assert!(
        error.contains(&format!(
            " and `get::SecondHomeUrl` at `/` (tests/get.rs:{second_line}:"
        )),
        "{error}"
    );
}

#[test]
fn router_is_an_error_only_when_a_path_repeats_and_names_the_first_two_added() {
    assert!(UrlRoutes::<Clinic>::new().router().is_ok());
    assert!(UrlRoutes::new().route_get_to::<HomeUrl>().router().is_ok());

    let routes = UrlRoutes::new().route_get_to::<HomeUrl>();
    let router = routes
        .route_get_to::<HomeUrl>()
        .route_get_to::<SecondHomeUrl>()
        .router();

    let error = router.unwrap_err().to_string();
    assert!(error.contains("`get::HomeUrl` at `/`"), "{error}");
    assert!(!error.contains("SecondHomeUrl"), "{error}");
}

#[tokio::test]
async fn a_text_segment_that_starts_with_a_colon_is_answered_at_that_text() {
    let app = UrlRoutes::new()
        .route_get_to::<OpeningHoursUrl>()
        .router()
        .unwrap()
        .with_state(Clinic::seaside());

    let answer_at = async |path: &str| {
        let request = Request::get(path).body(Body::empty()).unwrap();
        app.clone().oneshot(request).await.unwrap().status()
    };

    assert_eq!(answer_at("/:opening-hours").await, StatusCode::OK);
    assert_eq!(answer_at("/doctors").await, StatusCode::NOT_FOUND);
}

fn error_of_routing_only<U>() -> String
where
    U: Get<State = Clinic> + 'static,
{
    let router = UrlRoutes::new().route_get_to::<U>().router();
    router.map(|_| ()).unwrap_err().to_string()
}

#[test]
fn a_url_type_with_a_text_segment_that_is_empty_or_dots_is_an_error_that_names_it_and_its_line() {
    let routes = UrlRoutes::<Clinic>::new();
    let line = line!() + 1;
    let router = routes.route_get_to::<TwoDotsSegmentUrl>().router();

    let error = router.map(|_| ()).unwrap_err().to_string();
    assert!(
        error.starts_with(&format!(
            "`get::TwoDotsSegmentUrl` at `/doctors/%FF/reports` (tests/get.rs:{line}:"
        )),
        "{error}"
    );
    assert!(
        error.ends_with("holds the text segment `..`: a segment is never empty, `.` or `..`"),
        "{error}"
    );

    assert!(
        error_of_routing_only::<EmptySegmentUrl>()
            .ends_with("holds the text segment ``: a segment is never empty, `.` or `..`")
    );
    assert!(
        error_of_routing_only::<DotSegmentUrl>()
            .ends_with("holds the text segment `.`: a segment is never empty, `.` or `..`")
    );
}

#[tokio::test]
async fn get_at_a_path_with_a_parameter_calls_the_controller_with_the_url_read_from_it() {
    let clinic = Clinic::seaside();
    let app = app_that_answers_a_doctor(&clinic);

    let response = answer_of_get(&app, "/doctors/7").await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(body, "<h1>Doctor 7</h1>");
    assert_eq!(clinic.doctors_asked_for(), [7]);
}

#[tokio::test]
async fn another_spelling_of_a_url_answers_308_to_the_one_it_prints_and_calls_no_use_case() {
    let clinic = Clinic::seaside();
    let app = app_that_answers_a_doctor(&clinic);

    for another_spelling in ["/doctors/007", "/doctors/%37", "/doctors/+7"] {
        let response = answer_of_get(&app, another_spelling).await;

        assert_eq!(
            response.status(),
            StatusCode::PERMANENT_REDIRECT,
            "{another_spelling}"
        );
        assert_eq!(location(&response), "/doctors/7", "{another_spelling}");
    }
    assert_eq!(clinic.doctors_asked_for(), [0_u64; 0]);
}

#[tokio::test]
async fn the_redirect_to_the_printed_url_keeps_the_query_of_the_request() {
    let app = app_that_answers_a_doctor(&Clinic::seaside());

    let response = answer_of_get(&app, "/doctors/007?tab=notes&page=2").await;

    assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(location(&response), "/doctors/7?tab=notes&page=2");
}

#[tokio::test]
async fn a_path_that_does_not_read_as_a_url_of_its_route_answers_404_and_calls_no_use_case() {
    let clinic = Clinic::seaside();
    let app = app_that_answers_a_doctor(&clinic);

    for path in [
        "/doctors/seven",
        "/doctors/-7",
        "/doctors/%FF",
        "/doctors/..",
        "/doctors/7/",
    ] {
        let response = answer_of_get(&app, path).await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
    }
    assert_eq!(clinic.doctors_asked_for(), [0_u64; 0]);
}

#[test]
fn two_url_types_with_a_parameter_at_one_place_are_an_error_that_names_both_and_their_lines() {
    let first_line = line!() + 1;
    let routes = UrlRoutes::new().route_get_to::<DoctorUrl>();
    let second_line = line!() + 1;
    let router = routes.route_get_to::<SurgeonUrl>().router();

    let error = router.unwrap_err().to_string();

    assert!(
        error.starts_with(&format!(
            "two URL types answer GET at one route, which axum refuses: `get::DoctorUrl` at `/doctors/{{0}}` (tests/get.rs:{first_line}:"
        )),
        "{error}"
    );
    assert!(
        error.contains(&format!(
            " and `get::SurgeonUrl` at `/doctors/{{0}}` (tests/get.rs:{second_line}:"
        )),
        "{error}"
    );
}

#[tokio::test]
async fn a_text_segment_beside_a_parameter_is_no_error_and_axum_says_which_answers() {
    let clinic = Clinic::seaside();
    let app = UrlRoutes::new()
        .route_get_to::<DoctorUrl>()
        .route_get_to::<NewDoctorUrl>()
        .router()
        .unwrap()
        .with_state(clinic.clone());

    assert_eq!(
        answer_of_get(&app, "/doctors/7").await.status(),
        StatusCode::OK
    );
    assert_eq!(clinic.doctors_asked_for(), [7]);
}

fn a_spelling_of(doctor: u64) -> impl Strategy<Value = String> {
    let digits = doctor.to_string().chars().collect::<Vec<_>>();
    let each_digit_escaped_or_not = prop::collection::vec(any::<bool>(), digits.len());
    (0_usize..4, each_digit_escaped_or_not).prop_map(move |(zeros_before, escaped)| {
        let written_digits = digits
            .iter()
            .zip(escaped)
            .map(|(digit, escaped)| match escaped {
                true => format!("%{:02X}", u32::from(*digit)),
                false => digit.to_string(),
            })
            .collect::<String>();
        format!("/doctors/{}{written_digits}", "0".repeat(zeros_before))
    })
}

proptest! {
    #[test]
    fn any_spelling_of_a_url_answers_200_or_one_308_to_the_spelling_that_answers_200(
        (doctor, spelling) in any::<u64>().prop_flat_map(|doctor| (Just(doctor), a_spelling_of(doctor))),
    ) {
        let clinic = Clinic::seaside();
        let app = app_that_answers_a_doctor(&clinic);
        let printed_url = format!("/doctors/{doctor}");
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();

        let response = runtime.block_on(answer_of_get(&app, &spelling));

        if spelling == printed_url {
            prop_assert_eq!(response.status(), StatusCode::OK);
        } else {
            prop_assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
            prop_assert_eq!(location(&response), &printed_url);
            prop_assert_eq!(clinic.doctors_asked_for(), [0_u64; 0]);
            let response = runtime.block_on(answer_of_get(&app, &printed_url));
            prop_assert_eq!(response.status(), StatusCode::OK);
        }
        prop_assert_eq!(clinic.doctors_asked_for(), [doctor]);
    }
}
