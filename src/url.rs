use std::fmt;

/// A type whose values are the URLs of one kind, such as the URL of a clinic's home.
pub trait ResourceUrl {
    /// Where the URLs of this type are found.
    const PATH: UrlPath;
}

/// The path of a [`ResourceUrl`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UrlPath(&'static str);

impl UrlPath {
    /// The path `/`.
    pub const ROOT: Self = Self("/");

    pub(crate) fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for UrlPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}
