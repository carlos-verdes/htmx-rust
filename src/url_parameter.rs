use std::{borrow::Cow, num::NonZero};

/// The type of a parameter of a URL: it says how a parameter is read from text and how it is
/// printed as text. The text is plain: the library escapes it for the place it goes, a segment
/// of the path or a value of the query.
///
/// A segment is never empty, `.` or `..`: a browser removes `.` and `..` from a link before it
/// asks for it (RFC 3986, section 5.2.4), and reads a link that starts with an empty segment
/// (`//doctors`) as a link to another site. So a path that holds one of them reads as no URL,
/// and a parameter that gives one of them is printed as `%FF`, a segment that reads as no URL:
/// its link finds nothing, and nothing else.
///
/// The integers, the integers that are never zero (`NonZeroU64`) and `String` are parameters.
pub trait UrlParameter: Sized + 'static {
    /// The parameter written as `text`, when `text` is one.
    fn from_url_text(text: &str) -> Option<Self>;

    /// What this parameter prints in its place.
    fn url_text(&self) -> UrlParameterText<'_>;
}

/// The text of a parameter of a URL, as plain as the parameter holds it: made from text or
/// from an integer, so a parameter always has one.
///
/// ```
/// use htmx_rust::{UrlParameter, UrlParameterText};
///
/// pub struct DoctorUrn(u64);
///
/// impl UrlParameter for DoctorUrn {
///     fn from_url_text(text: &str) -> Option<Self> {
///         text.parse().ok().map(Self)
///     }
///
///     fn url_text(&self) -> UrlParameterText<'_> {
///         self.0.into()
///     }
/// }
///
/// assert_eq!(DoctorUrn(7).url_text(), UrlParameterText::from("7"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UrlParameterText<'parameter>(Cow<'parameter, str>);

impl UrlParameterText<'_> {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'parameter> From<&'parameter str> for UrlParameterText<'parameter> {
    fn from(text: &'parameter str) -> Self {
        Self(Cow::Borrowed(text))
    }
}

impl From<String> for UrlParameterText<'_> {
    fn from(text: String) -> Self {
        Self(Cow::Owned(text))
    }
}

macro_rules! an_integer_is_a_url_parameter {
    ($($integer:ty),+) => {$(
        impl UrlParameter for $integer {
            fn from_url_text(text: &str) -> Option<Self> {
                text.parse().ok()
            }

            fn url_text(&self) -> UrlParameterText<'_> {
                (*self).into()
            }
        }

        impl From<$integer> for UrlParameterText<'_> {
            fn from(integer: $integer) -> Self {
                integer.to_string().into()
            }
        }
    )+};
}

macro_rules! an_integer_and_the_one_that_is_never_zero_are_url_parameters {
    ($($integer:ty),+) => {
        an_integer_is_a_url_parameter!($($integer, NonZero<$integer>),+);
    };
}

an_integer_and_the_one_that_is_never_zero_are_url_parameters!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

impl UrlParameter for String {
    fn from_url_text(text: &str) -> Option<Self> {
        Some(text.to_owned())
    }

    fn url_text(&self) -> UrlParameterText<'_> {
        self.as_str().into()
    }
}

/// The type of a parameter a URL type holds: a [`UrlParameter`], which every URL of the type
/// writes once, or an `Option` of one, which a URL may leave out of its query. Only the
/// library implements it.
///
/// A segment of a path is always written, so an `Option` is the type of no parameter of a
/// segment:
///
/// ```compile_fail,E0277
/// # use htmx_rust::UrlPattern;
/// const DOCTOR: UrlPattern<(Option<u64>,)> =
///     UrlPattern::ROOT.segment("doctors").parameter::<Option<u64>>();
/// ```
pub trait UrlParameterOrOptionOfOne: sealed::ParameterOrOptionOfOne + Sized + 'static {
    /// The parameter of a URL of a request that writes `text` for it.
    fn from_text_written(text: TextWritten<'_>) -> Option<Self>;

    /// What a URL writes for this parameter, or nothing when it leaves the parameter out.
    fn text_to_write(&self) -> Option<UrlParameterText<'_>>;
}

impl<Parameter: UrlParameter> sealed::ParameterOrOptionOfOne for Parameter {}

impl<Parameter: UrlParameter> UrlParameterOrOptionOfOne for Parameter {
    fn from_text_written(text: TextWritten<'_>) -> Option<Self> {
        match text {
            TextWritten::Once(text) => Parameter::from_url_text(&text),
            TextWritten::Never | TextWritten::AsNoUrlWritesIt => None,
        }
    }

    fn text_to_write(&self) -> Option<UrlParameterText<'_>> {
        Some(self.url_text())
    }
}

impl<Parameter: UrlParameter> sealed::ParameterOrOptionOfOne for Option<Parameter> {}

/// An empty text reads as a parameter left out: it is what a form sends for an empty field.
impl<Parameter: UrlParameter> UrlParameterOrOptionOfOne for Option<Parameter> {
    fn from_text_written(text: TextWritten<'_>) -> Option<Self> {
        match text {
            TextWritten::Never => Some(None),
            TextWritten::Once(text) if text.is_empty() => Some(None),
            TextWritten::Once(text) => Parameter::from_url_text(&text).map(Some),
            TextWritten::AsNoUrlWritesIt => None,
        }
    }

    fn text_to_write(&self) -> Option<UrlParameterText<'_>> {
        self.as_ref().map(Parameter::url_text)
    }
}

/// The position of a parameter among the parameters of its URL type, counted from the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositionAmongTheParameters(pub(crate) usize);

/// What a request writes for one parameter.
pub enum TextWritten<'request> {
    Never,
    Once(Cow<'request, str>),
    AsNoUrlWritesIt,
}

/// What a request writes for the parameter at a position.
pub struct WrittenParameter<'request> {
    pub(crate) position: PositionAmongTheParameters,
    pub(crate) text: TextWritten<'request>,
}

/// Prints one parameter in its place in a URL, escaped for that place.
pub trait PrintsAParameter {
    /// Prints `text`, or what the place shows for a parameter left out.
    fn print(self, text: Option<UrlParameterText<'_>>);
}

/// The parameters of a [`UrlPattern`](crate::UrlPattern), in order: a tuple of the types of up to four of them.
/// Only the library implements it.
pub trait UrlParameters: sealed::Parameters + Sized + 'static {
    /// The same parameters, borrowed from a URL that holds them.
    type Borrowed<'url>;

    /// The parameters a request writes, when each is written as a URL of the type writes it.
    fn from_written_parameters<'request>(
        written_parameters: impl Iterator<Item = WrittenParameter<'request>>,
    ) -> Option<Self>;

    /// Prints the parameter at `position`.
    fn write_parameter_at(
        parameters: &Self::Borrowed<'_>,
        position: PositionAmongTheParameters,
        output: impl PrintsAParameter,
    );

    /// The name of the type of the parameter at `position`.
    fn type_name_of_parameter_at(position: PositionAmongTheParameters) -> Option<&'static str>;
}

pub(crate) mod sealed {
    pub trait Parameters {}

    pub trait ParameterOrOptionOfOne {}
}

impl sealed::Parameters for () {}

impl UrlParameters for () {
    type Borrowed<'url> = ();

    fn from_written_parameters<'request>(
        _: impl Iterator<Item = WrittenParameter<'request>>,
    ) -> Option<Self> {
        Some(())
    }

    fn write_parameter_at((): &(), _: PositionAmongTheParameters, _: impl PrintsAParameter) {}

    fn type_name_of_parameter_at(_: PositionAmongTheParameters) -> Option<&'static str> {
        None
    }
}
