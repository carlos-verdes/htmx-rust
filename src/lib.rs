#![doc = include_str!("../README.md")]

mod answer;
mod get;
mod html;
mod url;
mod urls;
mod view;

pub use answer::Answer;
pub use get::Get;
pub use html::Html;
pub use url::{ResourceUrl, UrlPath};
pub use urls::{AnsweredTwice, Urls};
pub use view::View;
