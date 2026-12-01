#![doc = include_str!("../README.md")]

mod answer;
mod get;
mod html;
mod url;
mod url_routes;
mod view;

pub use answer::Answer;
pub use get::Get;
pub use html::Html;
pub use url::{ResourceUrl, UrlPath};
pub use url_routes::{OverlappingUrlRoutes, UrlRoutes};
pub use view::View;
