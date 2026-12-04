use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE, request::Parts},
};
use htmx_rust::{Answer, Get, Html, ResourceUrl, UrlPath, UrlRoutes, View};
use tower::ServiceExt;

#[derive(Clone)]
struct Clinic {
    name: &'static str,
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

    async fn get(_request: &Parts, clinic: &Clinic) -> Home {
        Home {
            clinic: clinic.name,
        }
    }

    fn present(home: Home) -> Answer<HomeView> {
        Answer::ok(HomeView(home))
    }
}

struct SecondHomeUrl;

impl ResourceUrl for SecondHomeUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT;

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

impl Get for SecondHomeUrl {
    type State = Clinic;
    type Resource = Home;
    type View = HomeView;

    async fn get(request: &Parts, clinic: &Clinic) -> Home {
        HomeUrl::get(request, clinic).await
    }

    fn present(home: Home) -> Answer<HomeView> {
        HomeUrl::present(home)
    }
}

#[tokio::test]
async fn get_at_a_url_answers_200_with_the_html_its_view_draws() {
    let clinic = Clinic { name: "Seaside" };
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
            "two URL routes answer GET at paths that overlap: `get::HomeUrl` at `/` (tests/get.rs:{first_line}:"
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

struct OpeningHoursUrl;

impl ResourceUrl for OpeningHoursUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT.segment(":opening-hours");

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

impl Get for OpeningHoursUrl {
    type State = Clinic;
    type Resource = Home;
    type View = HomeView;

    async fn get(request: &Parts, clinic: &Clinic) -> Home {
        HomeUrl::get(request, clinic).await
    }

    fn present(home: Home) -> Answer<HomeView> {
        HomeUrl::present(home)
    }
}

#[tokio::test]
async fn a_text_segment_that_starts_with_a_colon_is_answered_at_that_text() {
    let app = UrlRoutes::new()
        .route_get_to::<OpeningHoursUrl>()
        .router()
        .unwrap()
        .with_state(Clinic { name: "Seaside" });

    let answer_at = async |path: &str| {
        let request = Request::get(path).body(Body::empty()).unwrap();
        app.clone().oneshot(request).await.unwrap().status()
    };

    assert_eq!(answer_at("/:opening-hours").await, StatusCode::OK);
    assert_eq!(answer_at("/doctors").await, StatusCode::NOT_FOUND);
}

struct EmptySegmentUrl;

impl ResourceUrl for EmptySegmentUrl {
    type Parameters = ();

    const PATH: UrlPath = UrlPath::ROOT.segment("");

    fn from_parameters((): ()) -> Self {
        Self
    }

    fn parameters(&self) {}
}

impl Get for EmptySegmentUrl {
    type State = Clinic;
    type Resource = Home;
    type View = HomeView;

    async fn get(request: &Parts, clinic: &Clinic) -> Home {
        HomeUrl::get(request, clinic).await
    }

    fn present(home: Home) -> Answer<HomeView> {
        HomeUrl::present(home)
    }
}

#[test]
fn two_url_types_whose_paths_print_the_same_text_are_an_error() {
    assert_eq!(
        HomeUrl.display().to_string(),
        EmptySegmentUrl.display().to_string()
    );

    let router = UrlRoutes::<Clinic>::new()
        .route_get_to::<HomeUrl>()
        .route_get_to::<EmptySegmentUrl>()
        .router();

    assert!(router.is_err());
}
