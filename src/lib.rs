#![doc = include_str!("../README.md")]

mod answer;
mod get;
mod html;
mod resource;
mod url;
mod url_path;
mod url_routes;
mod view;

pub use answer::Answer;
pub use get::Get;
pub use html::Html;
pub use resource::Resource;
pub use url::{ResourceUrl, ResourceUrlAsText};
pub use url_path::{UrlPath, UrlPathParameter, UrlPathParameters};
pub use url_routes::{UrlRoutes, UrlRoutesAtOnePlace};
pub use view::View;
