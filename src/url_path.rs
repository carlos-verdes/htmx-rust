use std::{
    fmt::{self, Display, Write},
    marker::PhantomData,
};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

/// The path of a [`ResourceUrl`](crate::ResourceUrl): its segments in order, each one a text or
/// a parameter. `Parameters` holds the types of its parameters, in order, as a tuple.
///
/// A path is built in a `const`, one segment after another:
///
/// ```
/// # use htmx_rust::UrlPath;
/// const DOCTOR: UrlPath<(u64,)> = UrlPath::ROOT.segment("doctors").parameter::<u64>();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UrlPath<Parameters = ()> {
    segments: Option<UrlPathSegments>,
    parameters: PhantomData<fn() -> Parameters>,
}

/// The segments of a path that has at least one: the last, and the ones before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UrlPathSegments {
    last: UrlPathSegment,
    before: Option<&'static UrlPathSegments>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UrlPathSegment {
    Text(&'static str),
    Parameter,
}

impl UrlPath {
    /// The path `/`.
    pub const ROOT: Self = Self {
        segments: None,
        parameters: PhantomData,
    };
}

impl<Parameters: 'static> UrlPath<Parameters> {
    /// This path followed by a segment that is always `text`.
    pub const fn segment(&'static self, text: &'static str) -> Self {
        self.followed_by(UrlPathSegment::Text(text))
    }

    const fn followed_by<ParametersAfter>(
        &'static self,
        last: UrlPathSegment,
    ) -> UrlPath<ParametersAfter> {
        UrlPath {
            segments: Some(UrlPathSegments {
                last,
                before: self.segments.as_ref(),
            }),
            parameters: PhantomData,
        }
    }
}

impl<Parameters: UrlPathParameters> UrlPath<Parameters> {
    /// The parameters written in `path`, when `path` is written as this path says.
    pub(crate) fn parameters_in(&self, path: &str) -> Option<Parameters> {
        let written_segments = path.strip_prefix('/')?;
        let Some(segments) = self.segments else {
            return if written_segments.is_empty() {
                Parameters::from_segments_last_first(std::iter::empty())
            } else {
                None
            };
        };
        let mut written_last_first = written_segments.rsplit('/');
        for segment in segments.last_first() {
            let written_segment = written_last_first.next()?;
            if let UrlPathSegment::Text(text) = segment {
                let written_text = percent_decode_str(written_segment).decode_utf8().ok()?;
                if written_text != text {
                    return None;
                }
            }
        }
        if written_last_first.next().is_some() {
            return None;
        }
        Parameters::from_segments_last_first(
            segments
                .last_first()
                .zip(written_segments.rsplit('/'))
                .filter_map(|(segment, written_segment)| {
                    (segment == UrlPathSegment::Parameter).then_some(written_segment)
                }),
        )
    }

    /// Writes this path with each parameter in its place.
    pub(crate) fn write(
        &self,
        parameters: &Parameters::Borrowed<'_>,
        output: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match &self.segments {
            Some(segments) => segments
                .write_and_count_parameters::<Parameters>(parameters, output)
                .map(|_parameters_written| ()),
            None => output.write_char('/'),
        }
    }
}

impl Display for UrlPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write(&(), formatter)
    }
}

impl UrlPathSegments {
    fn last_first(self) -> impl Iterator<Item = UrlPathSegment> {
        std::iter::successors(Some(self), |segments| segments.before.copied())
            .map(|segments| segments.last)
    }

    fn write_and_count_parameters<Parameters: UrlPathParameters>(
        &self,
        parameters: &Parameters::Borrowed<'_>,
        output: &mut fmt::Formatter<'_>,
    ) -> Result<usize, fmt::Error> {
        let parameters_before = match self.before {
            Some(before) => before.write_and_count_parameters::<Parameters>(parameters, output)?,
            None => 0,
        };
        output.write_char('/')?;
        let mut segment = PercentEncodedSegment(output);
        match self.last {
            UrlPathSegment::Text(text) => {
                segment.write_str(text)?;
                Ok(parameters_before)
            }
            UrlPathSegment::Parameter => {
                Parameters::write_parameter(parameters, parameters_before, &mut segment)?;
                Ok(parameters_before.saturating_add(1))
            }
        }
    }
}

/// Every character but the ones a segment may hold as they are (`pchar`, RFC 3986 section 3.3).
const NOT_A_SEGMENT_CHARACTER: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'!')
    .remove(b'$')
    .remove(b'&')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')')
    .remove(b'*')
    .remove(b'+')
    .remove(b',')
    .remove(b';')
    .remove(b'=')
    .remove(b':')
    .remove(b'@');

/// Writes text as one segment of a path: what a segment cannot hold is percent-encoded.
struct PercentEncodedSegment<'formatter, 'buffer>(&'formatter mut fmt::Formatter<'buffer>);

impl Write for PercentEncodedSegment<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        utf8_percent_encode(text, NOT_A_SEGMENT_CHARACTER).fmt(self.0)
    }
}

/// A type that can be a parameter of a [`UrlPath`]: it says how it is read from one segment
/// and how it is printed to one. The text is plain: the library escapes it.
pub trait UrlPathParameter: Sized + 'static {
    /// The parameter written as `segment`, when `segment` is one.
    fn from_url_path_segment(segment: &str) -> Option<Self>;

    /// What this parameter prints in its segment.
    fn url_path_segment(&self) -> impl Display;
}

macro_rules! an_integer_is_a_url_path_parameter {
    ($($integer:ty),+) => {$(
        impl UrlPathParameter for $integer {
            fn from_url_path_segment(segment: &str) -> Option<Self> {
                segment.parse().ok()
            }

            fn url_path_segment(&self) -> impl Display {
                self
            }
        }
    )+};
}

an_integer_is_a_url_path_parameter!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

fn parameter_in<Parameter: UrlPathParameter>(written_segment: &str) -> Option<Parameter> {
    let segment = percent_decode_str(written_segment).decode_utf8().ok()?;
    Parameter::from_url_path_segment(&segment)
}

/// The parameters of a [`UrlPath`], in order: a tuple of up to four [`UrlPathParameter`]s.
pub trait UrlPathParameters: Sized + 'static {
    /// The same parameters, borrowed from a URL that holds them.
    type Borrowed<'url>;

    /// The parameters written in the segments of a path, given from the last one to the first.
    fn from_segments_last_first<'path>(
        written_segments: impl Iterator<Item = &'path str>,
    ) -> Option<Self>;

    /// Writes the parameter at `index`, counted from the first one.
    fn write_parameter(
        parameters: &Self::Borrowed<'_>,
        index: usize,
        output: &mut impl Write,
    ) -> fmt::Result;
}

impl UrlPathParameters for () {
    type Borrowed<'url> = ();

    fn from_segments_last_first<'path>(_: impl Iterator<Item = &'path str>) -> Option<Self> {
        Some(())
    }

    fn write_parameter((): &(), _: usize, _: &mut impl Write) -> fmt::Result {
        Ok(())
    }
}

macro_rules! a_tuple_holds_url_path_parameters {
    ($(($parameter:ident, $index:literal)),+; last first: $($last_first:ident),+) => {
        impl<$($parameter: UrlPathParameter),+> UrlPathParameters for ($($parameter,)+) {
            type Borrowed<'url> = ($(&'url $parameter,)+);

            #[allow(non_snake_case)]
            fn from_segments_last_first<'path>(
                mut written_segments: impl Iterator<Item = &'path str>,
            ) -> Option<Self> {
                $(let $last_first = parameter_in::<$last_first>(written_segments.next()?)?;)+
                Some(($($parameter,)+))
            }

            #[allow(non_snake_case)]
            fn write_parameter(
                ($($parameter,)+): &Self::Borrowed<'_>,
                index: usize,
                output: &mut impl Write,
            ) -> fmt::Result {
                $(if index == $index {
                    return write!(output, "{}", $parameter.url_path_segment());
                })+
                Ok(())
            }
        }
    };
}

a_tuple_holds_url_path_parameters!((A, 0); last first: A);
a_tuple_holds_url_path_parameters!((A, 0), (B, 1); last first: B, A);
a_tuple_holds_url_path_parameters!((A, 0), (B, 1), (C, 2); last first: C, B, A);
a_tuple_holds_url_path_parameters!((A, 0), (B, 1), (C, 2), (D, 3); last first: D, C, B, A);

macro_rules! a_url_path_takes_one_more_parameter {
    ($($parameter:ident),*) => {
        impl<$($parameter: UrlPathParameter),*> UrlPath<($($parameter,)*)> {
            /// This path followed by a segment that holds a `Parameter`.
            pub const fn parameter<Parameter: UrlPathParameter>(
                &'static self,
            ) -> UrlPath<($($parameter,)* Parameter,)> {
                self.followed_by(UrlPathSegment::Parameter)
            }
        }
    };
}

a_url_path_takes_one_more_parameter!();
a_url_path_takes_one_more_parameter!(A);
a_url_path_takes_one_more_parameter!(A, B);
a_url_path_takes_one_more_parameter!(A, B, C);
