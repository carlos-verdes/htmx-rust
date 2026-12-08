use std::fmt::{self, Display};

use crate::{ResourceUrl, UrlParameter, UrlPattern};

/// The URL type of a related URL that is never given: no URL is of it.
///
/// What a GET returns says whether it gives an `up` link. What never gives one says so:
///
/// ```
/// use htmx_rust::{NoUrl, RelatedUrl, relation::Up};
///
/// pub struct Home;
///
/// impl RelatedUrl<Up> for Home {
///     type Url = NoUrl;
///
///     fn related_url(&self, _: Up) -> Option<NoUrl> {
///         None
///     }
/// }
///
/// assert!(Home.related_url(Up).is_none());
/// ```
pub enum NoUrl {}

impl UrlParameter for NoUrl {
    fn from_url_text(_: &str) -> Option<Self> {
        None
    }

    fn url_text(&self) -> impl Display {
        self
    }
}

impl Display for NoUrl {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {}
    }
}

impl ResourceUrl for NoUrl {
    type Parameters = (Self,);

    const URL_PATTERN: UrlPattern<(Self,)> = UrlPattern::ROOT.parameter::<Self>();

    fn from_parameters((no_url,): (Self,)) -> Self {
        no_url
    }

    fn parameters(&self) -> (&Self,) {
        (self,)
    }
}
