#![doc = include_str!("../README.md")]

mod answer;
mod const_list;
mod get;
mod html;
mod no_url;
mod related_url;
pub mod relation;
mod resource;
mod up_url;
mod url;
mod url_parameter;
mod url_path_segment;
mod url_pattern;
mod url_query;
mod url_routes;
mod view;

pub use answer::Answer;
pub use get::Get;
pub use html::Html;
pub use no_url::NoUrl;
pub use related_url::RelatedUrl;
pub use resource::Resource;
pub use up_url::UpUrl;
pub use url::{ResourceUrl, ResourceUrlAsText};
pub use url_parameter::{UrlParameter, UrlParameterOrOptionOfOne, UrlParameters};
pub use url_pattern::UrlPattern;
pub use url_routes::{UrlRoutes, UrlRoutesAtOnePlace};
pub use view::{DrawnInside, View, ViewWithOutlet};
