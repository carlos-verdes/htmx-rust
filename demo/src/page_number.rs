use std::{
    fmt::{self, Display},
    num::NonZeroU64,
};

use htmx_rust::{UrlParameter, UrlParameterText};

/// Which page of what a search found: the first is `1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageNumber(NonZeroU64);

impl PageNumber {
    pub const FIRST: Self = Self(NonZeroU64::MIN);

    pub fn next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }

    pub fn previous(self) -> Option<Self> {
        NonZeroU64::new(self.0.get().checked_sub(1)?).map(Self)
    }

    pub fn pages_before(self) -> usize {
        usize::try_from(self.0.get().saturating_sub(1)).unwrap_or(usize::MAX)
    }
}

impl UrlParameter for PageNumber {
    fn from_url_text(text: &str) -> Option<Self> {
        NonZeroU64::from_url_text(text).map(Self)
    }

    fn url_text(&self) -> UrlParameterText<'_> {
        self.0.into()
    }
}

impl Display for PageNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
