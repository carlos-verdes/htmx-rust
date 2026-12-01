#![cfg_attr(
    not(test),
    forbid(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::indexing_slicing,
        clippy::string_slice,
        clippy::arithmetic_side_effects,
        clippy::disallowed_macros,
        clippy::disallowed_methods
    )
)]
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
