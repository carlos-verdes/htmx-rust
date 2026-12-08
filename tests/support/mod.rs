use std::fmt::{self, Display};

use htmx_rust::UrlParameter;

/// A URN no URL can print: what its type gives for its segment fails to write.
#[derive(Clone)]
pub struct UrnThatFailsToPrint(pub u64);

impl From<UrnThatFailsToPrint> for u64 {
    fn from(urn: UrnThatFailsToPrint) -> Self {
        urn.0
    }
}

struct TextThatFailsToPrint;

impl Display for TextThatFailsToPrint {
    fn fmt(&self, _formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        Err(fmt::Error)
    }
}

impl UrlParameter for UrnThatFailsToPrint {
    fn from_url_text(segment: &str) -> Option<Self> {
        segment.parse().ok().map(Self)
    }

    fn url_text(&self) -> impl Display {
        TextThatFailsToPrint
    }
}
