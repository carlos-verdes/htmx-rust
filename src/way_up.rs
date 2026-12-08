use std::{any::TypeId, collections::HashMap, future::ready, pin::Pin};

use axum::http::request::Parts;

use crate::{Get, Html, Outlet, Related, Relation, UntypedUrl, View};

/// The most views the library draws one inside another for one request. A way up with more,
/// such as one that leads back to where it started, is answered `500`.
pub const MOST_VIEWS_ONE_INSIDE_ANOTHER: usize = 16;

/// Why the views on the way up of the view requested were not drawn around it.
pub(crate) enum WayUpCannotBeDrawn {
    /// An `up` is of a URL type that was not added to the `UrlRoutes` of the URL requested.
    UpOfAUrlTypeNotRouted,
    /// An `up` fails to print, or prints what reads as no URL of its URL type.
    UpThatReadsAsNoUrl,
    ViewThatDoesNotDrawWhatIsInsideIt,
    MoreViewsThanTheMostOneInsideAnother,
}

/// What a view drew in the outlet the library gave it, and where it is drawn in turn.
pub(crate) struct Drawn {
    html: Html,
    outlet: Outlet,
    up_url: Option<UntypedUrl>,
}

impl Drawn {
    fn by(view: &impl View, outlet: Outlet, up_url: Option<UntypedUrl>) -> Self {
        Self {
            html: view.draw(&outlet),
            outlet,
            up_url,
        }
    }

    fn holds_what_is_drawn_inside_its_outlet(&self) -> bool {
        self.outlet
            .drawn_inside()
            .is_none_or(|drawn_inside| self.html.as_str().contains(drawn_inside.as_str()))
    }

    fn into_outlet_of_the_view_around(self) -> Outlet {
        Outlet::with(self.html, self.outlet.into_title_of_innermost_view())
    }
}

type DrawnAround<'request> =
    Pin<Box<dyn Future<Output = Result<Drawn, WayUpCannotBeDrawn>> + Send + 'request>>;

/// Draws the view of a URL of one URL type around what is drawn inside it.
type DrawAround<State> = for<'request> fn(
    &UntypedUrl,
    Outlet,
    &'request Parts,
    &'request State,
) -> DrawnAround<'request>;

/// What draws the view of a URL around what is drawn inside it, for each URL type one
/// `UrlRoutes` answers GET at: where an `up` can lead.
pub(crate) struct DrawAroundByUrlType<State>(HashMap<TypeId, DrawAround<State>>);

impl<State: Sync> DrawAroundByUrlType<State> {
    pub(crate) fn new() -> Self {
        Self(HashMap::new())
    }

    pub(crate) fn add<U>(&mut self)
    where
        U: Get<State = State> + 'static,
    {
        self.0.insert(TypeId::of::<U>(), draw_around::<U>);
    }

    /// What the view requested drew, inside the view at its `up`, inside the view at the `up`
    /// of that one, and so on until one gives no `up`.
    pub(crate) async fn draw_inside_the_views_on_the_way_up(
        &self,
        view_requested: Drawn,
        request: &Parts,
        state: &State,
    ) -> Result<Html, WayUpCannotBeDrawn> {
        let mut drawn = view_requested;
        for _view_around in 1..MOST_VIEWS_ONE_INSIDE_ANOTHER {
            let Some(up_url) = drawn.up_url.take() else {
                return Ok(drawn.html);
            };
            let draw_around = self
                .0
                .get(&up_url.url_type())
                .ok_or(WayUpCannotBeDrawn::UpOfAUrlTypeNotRouted)?;
            let outlet = drawn.into_outlet_of_the_view_around();
            drawn = draw_around(&up_url, outlet, request, state).await?;
        }
        match drawn.up_url {
            None => Ok(drawn.html),
            Some(_up_of_one_view_too_many) => {
                Err(WayUpCannotBeDrawn::MoreViewsThanTheMostOneInsideAnother)
            }
        }
    }
}

/// What the view of `url` draws with nothing in its outlet.
pub(crate) fn draw_view_requested<U: Get>(
    url: U,
    request: &Parts,
    state: &U::State,
) -> impl Future<Output = Drawn> + Send {
    let view_and_up_url = view_and_up_url_at(url, request, state);
    async {
        let (view, up_url) = view_and_up_url.await;
        Drawn::by(&view, Outlet::with_nothing_inside(view.title()), up_url)
    }
}

fn draw_around<'request, U>(
    up_url: &UntypedUrl,
    outlet: Outlet,
    request: &'request Parts,
    state: &'request U::State,
) -> DrawnAround<'request>
where
    U: Get + 'static,
    U::State: Sync,
{
    let Some(url) = up_url.read_as::<U>() else {
        return Box::pin(ready(Err(WayUpCannotBeDrawn::UpThatReadsAsNoUrl)));
    };
    let view_and_up_url = view_and_up_url_at(url, request, state);
    Box::pin(async {
        let (view, up_url) = view_and_up_url.await;
        let drawn = Drawn::by(&view, outlet, up_url);
        if drawn.holds_what_is_drawn_inside_its_outlet() {
            Ok(drawn)
        } else {
            Err(WayUpCannotBeDrawn::ViewThatDoesNotDrawWhatIsInsideIt)
        }
    })
}

/// The view of what the use case of `url` returned, and the `up` it gives. A URL type need not
/// be `Send`, so its controller is asked before the future that waits for it is made.
fn view_and_up_url_at<U: Get>(
    url: U,
    request: &Parts,
    state: &U::State,
) -> impl Future<Output = (U::View, Option<UntypedUrl>)> + Send {
    let asked_of_the_controller = url.get(request, state);
    async {
        let resource = asked_of_the_controller.await;
        let up_url = resource.get_related_url(Relation::UP);
        (U::present(resource).into_view(), up_url)
    }
}
