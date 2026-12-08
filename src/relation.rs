use std::fmt::{self, Display};

/// What a related URL is to what gives it, such as `next` or `up`. A relation is its name, the
/// one a view writes in `rel`.
///
/// The library has the relations of the
/// [registry of link relations](https://www.iana.org/assignments/link-relations) an app is most
/// likely to give, and an app declares its own the same way:
///
/// ```
/// use htmx_rust::Relation;
///
/// pub const CANCEL: Relation = Relation::named("cancel");
///
/// assert_eq!(CANCEL.to_string(), "cancel");
/// assert_eq!(Relation::PREVIOUS.to_string(), "prev");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relation {
    name: &'static str,
}

impl Relation {
    /// The next one in the series the resource is part of.
    pub const NEXT: Self = Self::named("next");

    /// The previous one in the series the resource is part of.
    pub const PREVIOUS: Self = Self::named("prev");

    /// The first one of the series the resource is part of.
    pub const FIRST: Self = Self::named("first");

    /// The last one of the series the resource is part of.
    pub const LAST: Self = Self::named("last");

    /// The parent of what gives it.
    pub const UP: Self = Self::named("up");

    pub const fn named(name: &'static str) -> Self {
        Self { name }
    }
}

impl Display for Relation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name)
    }
}
