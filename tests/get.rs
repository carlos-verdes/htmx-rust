use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE, request::Parts},
};
use htmx_rust::{Answer, Get, Html, ResourceUrl, UrlPath, Urls, View};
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
    const PATH: UrlPath = UrlPath::ROOT;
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
    const PATH: UrlPath = UrlPath::ROOT;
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
    let app = Urls::new()
        .get::<HomeUrl>()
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
fn two_url_types_that_answer_get_at_one_path_are_an_error() {
    let router = Urls::new().get::<HomeUrl>().get::<SecondHomeUrl>().router();

    assert_eq!(
        router.unwrap_err().to_string(),
        "GET at `/` is answered by more than one URL type"
    );
}
