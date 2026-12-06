use std::{
    any::type_name,
    borrow::Cow,
    fmt::{self, Display, Write},
    marker::PhantomData,
};

use crate::ResourceUrl;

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
pub struct UrlPath<Parameters = ()> {
    segments: Option<UrlPathSegments>,
    parameters: PhantomData<fn() -> Parameters>,
}

impl<Parameters> Clone for UrlPath<Parameters> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Parameters> Copy for UrlPath<Parameters> {}

impl<Parameters> PartialEq for UrlPath<Parameters> {
    fn eq(&self, other: &Self) -> bool {
        self.segments == other.segments
    }
}

impl<Parameters> Eq for UrlPath<Parameters> {}

impl<Parameters> fmt::Debug for UrlPath<Parameters> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UrlPath")
            .field("segments", &self.segments)
            .finish()
    }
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
    Parameter { position: usize },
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
    ///
    /// A URL type whose path holds a `text` that is empty, `.` or `..` does not compile once a
    /// URL of it is printed, read or routed: a segment is never one of them
    /// ([`UrlPathParameter`] says why).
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

impl<Parameters> UrlPath<Parameters> {
    const fn holds_a_text_segment_that_is_empty_or_dots(&self) -> bool {
        let mut segments_not_yet_looked_at = self.segments.as_ref();
        while let Some(UrlPathSegments { last, before }) = segments_not_yet_looked_at {
            if let UrlPathSegment::Text(text) = last
                && is_empty_or_dots(text)
            {
                return true;
            }
            segments_not_yet_looked_at = *before;
        }
        false
    }
}

/// The path of a URL type, which the compiler refuses when a text segment of it is empty, `.`
/// or `..`. A path is read, printed and routed only as one of these.
pub(crate) struct UrlPathWithoutATextSegmentThatIsEmptyOrDots<Parameters>(UrlPath<Parameters>);

impl<Parameters: UrlPathParameters> UrlPathWithoutATextSegmentThatIsEmptyOrDots<Parameters> {
    pub(crate) fn of<Url: ResourceUrl<Parameters = Parameters>>() -> Self {
        const {
            if Url::PATH.holds_a_text_segment_that_is_empty_or_dots() {
                panic!(
                    "the path of this URL type holds a text segment that is empty, `.` or `..`, which a segment never is"
                );
            }
        }
        Self(Url::PATH)
    }

    /// The parameters written in `path`, when `path` is written as this path says.
    pub(crate) fn parameters_in(&self, path: &str) -> Option<Parameters> {
        let written_segments = path.strip_prefix('/')?;
        let Some(segments) = self.0.segments else {
            return if written_segments.is_empty() {
                Parameters::from_positions_and_written_segments(std::iter::empty())
            } else {
                None
            };
        };
        let mut written_last_first = written_segments.rsplit('/');
        for segment in segments.last_first() {
            let written_segment = written_last_first.next()?;
            if let UrlPathSegment::Text(text) = segment
                && unescaped(written_segment)? != text
            {
                return None;
            }
        }
        if written_last_first.next().is_some() {
            return None;
        }
        Parameters::from_positions_and_written_segments(
            segments
                .last_first()
                .zip(written_segments.rsplit('/'))
                .filter_map(|(segment, written_segment)| match segment {
                    UrlPathSegment::Parameter { position } => Some((position, written_segment)),
                    UrlPathSegment::Text(_) => None,
                }),
        )
    }

    /// Writes this path with each parameter in its place.
    pub(crate) fn write(
        &self,
        parameters: &Parameters::Borrowed<'_>,
        output: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        self.write_with_each_parameter_written_by(output, &|position, output| {
            let mut segment = PrintedSegment::new(output);
            Parameters::write_parameter_at(parameters, position, &mut segment)?;
            segment.finish()
        })
    }
}

impl<Parameters> UrlPathWithoutATextSegmentThatIsEmptyOrDots<Parameters> {
    /// Writes this path with what `write_parameter_at` writes where the parameter at each
    /// position goes, counted from the first.
    pub(crate) fn write_with_each_parameter_written_by(
        &self,
        output: &mut fmt::Formatter<'_>,
        write_parameter_at: &impl Fn(usize, &mut fmt::Formatter<'_>) -> fmt::Result,
    ) -> fmt::Result {
        match &self.0.segments {
            Some(segments) => segments.write(output, write_parameter_at),
            None => output.write_char('/'),
        }
    }
}

impl UrlPathSegments {
    fn last_first(self) -> impl Iterator<Item = UrlPathSegment> {
        std::iter::successors(Some(self), |segments| segments.before.copied())
            .map(|segments| segments.last)
    }

    fn write(
        &self,
        output: &mut fmt::Formatter<'_>,
        write_parameter_at: &impl Fn(usize, &mut fmt::Formatter<'_>) -> fmt::Result,
    ) -> fmt::Result {
        if let Some(before) = self.before {
            before.write(output, write_parameter_at)?;
        }
        output.write_char('/')?;
        match self.last {
            UrlPathSegment::Text(text) => {
                let mut segment = PrintedSegment::new(output);
                segment.write_str(text)?;
                segment.finish()
            }
            UrlPathSegment::Parameter { position } => write_parameter_at(position, output),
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

const SEGMENT_THAT_READS_AS_NO_URL: &str = "%FF";

/// Writes text as one segment of a path. What a segment cannot hold is percent-encoded, and a
/// text that is empty, `.` or `..` is written as [`SEGMENT_THAT_READS_AS_NO_URL`].
struct PrintedSegment<'formatter, 'buffer> {
    output: &'formatter mut fmt::Formatter<'buffer>,
    text_so_far: TextOfASegmentSoFar,
}

#[derive(Clone, Copy)]
enum TextOfASegmentSoFar {
    /// Nothing, one dot or two: held back, because the whole text may be empty or dots.
    AtMostTwoDots {
        dots: usize,
    },
    NeitherEmptyNorDots,
}

impl<'formatter, 'buffer> PrintedSegment<'formatter, 'buffer> {
    fn new(output: &'formatter mut fmt::Formatter<'buffer>) -> Self {
        Self {
            output,
            text_so_far: TextOfASegmentSoFar::AtMostTwoDots { dots: 0 },
        }
    }

    fn finish(self) -> fmt::Result {
        match self.text_so_far {
            TextOfASegmentSoFar::AtMostTwoDots { .. } => {
                self.output.write_str(SEGMENT_THAT_READS_AS_NO_URL)
            }
            TextOfASegmentSoFar::NeitherEmptyNorDots => Ok(()),
        }
    }
}

impl Write for PrintedSegment<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if let TextOfASegmentSoFar::AtMostTwoDots { dots } = self.text_so_far {
            let text_after_its_dots = text.trim_start_matches('.');
            let dots_of_text = text.len().saturating_sub(text_after_its_dots.len());
            let dots = dots.saturating_add(dots_of_text);
            if text_after_its_dots.is_empty() && dots <= 2 {
                self.text_so_far = TextOfASegmentSoFar::AtMostTwoDots { dots };
                return Ok(());
            }
            self.text_so_far = TextOfASegmentSoFar::NeitherEmptyNorDots;
            for _ in 0..dots {
                self.output.write_char('.')?;
            }
            return utf8_percent_encode(text_after_its_dots, NOT_A_SEGMENT_CHARACTER)
                .fmt(self.output);
        }
        utf8_percent_encode(text, NOT_A_SEGMENT_CHARACTER).fmt(self.output)
    }
}

/// The type of a parameter of a [`UrlPath`]: it says how a parameter is read from one segment
/// and how it is printed to one. The text is plain: the library escapes it.
///
/// A segment is never empty, `.` or `..`: a browser removes `.` and `..` from a link before it
/// asks for it (RFC 3986, section 5.2.4), and reads a link that starts with an empty segment
/// (`//doctors`) as a link to another site. So a path that holds one of them reads as no URL,
/// and a parameter that gives one of them is printed as `%FF`, a segment that reads as no URL:
/// its link finds nothing, and nothing else.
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

const fn is_empty_or_dots(segment: &str) -> bool {
    matches!(segment.as_bytes(), b"" | b"." | b"..")
}

fn unescaped(written_segment: &str) -> Option<Cow<'_, str>> {
    percent_decode_str(written_segment).decode_utf8().ok()
}

fn parameter_in<Parameter: UrlPathParameter>(written_segment: &str) -> Option<Parameter> {
    let segment = unescaped(written_segment)?;
    if is_empty_or_dots(&segment) {
        return None;
    }
    Parameter::from_url_path_segment(&segment)
}

/// The parameters of a [`UrlPath`], in order: a tuple of the types of up to four of them.
/// Only the library implements it.
pub trait UrlPathParameters: sealed::Sealed + Sized + 'static {
    /// The same parameters, borrowed from a URL that holds them.
    type Borrowed<'url>;

    /// The parameters written in a path, each given with its position, counted from the first.
    fn from_positions_and_written_segments<'path>(
        positions_and_written_segments: impl Iterator<Item = (usize, &'path str)>,
    ) -> Option<Self>;

    /// Writes the parameter at `position`, counted from the first.
    fn write_parameter_at(
        parameters: &Self::Borrowed<'_>,
        position: usize,
        output: &mut impl Write,
    ) -> fmt::Result;

    /// Writes the name of the type of the parameter at `position`, counted from the first.
    fn write_type_name_of_parameter_at(position: usize, output: &mut impl Write) -> fmt::Result;
}

mod sealed {
    pub trait Sealed {}
}

impl sealed::Sealed for () {}

impl UrlPathParameters for () {
    type Borrowed<'url> = ();

    fn from_positions_and_written_segments<'path>(
        _: impl Iterator<Item = (usize, &'path str)>,
    ) -> Option<Self> {
        Some(())
    }

    fn write_parameter_at((): &(), _: usize, _: &mut impl Write) -> fmt::Result {
        Ok(())
    }

    fn write_type_name_of_parameter_at(_: usize, _: &mut impl Write) -> fmt::Result {
        Ok(())
    }
}

macro_rules! a_url_path_takes_up_to_these_parameters {
    ($(($before:ident, $position:literal)),*;) => {};
    (
        $(($before:ident, $position:literal)),*;
        ($last:ident, $last_position:literal)
        $(, ($after:ident, $after_position:literal))*
    ) => {
        impl<$($before: UrlPathParameter),*> UrlPath<($($before,)*)> {
            /// This path followed by a segment that holds one more parameter.
            pub const fn parameter<$last: UrlPathParameter>(
                &'static self,
            ) -> UrlPath<($($before,)* $last,)> {
                self.followed_by(UrlPathSegment::Parameter {
                    position: $last_position,
                })
            }
        }

        impl<$($before: UrlPathParameter,)* $last: UrlPathParameter> sealed::Sealed
            for ($($before,)* $last,)
        {
        }

        impl<$($before: UrlPathParameter,)* $last: UrlPathParameter> UrlPathParameters
            for ($($before,)* $last,)
        {
            type Borrowed<'url> = ($(&'url $before,)* &'url $last,);

            #[allow(non_snake_case)]
            fn from_positions_and_written_segments<'path>(
                positions_and_written_segments: impl Iterator<Item = (usize, &'path str)>,
            ) -> Option<Self> {
                $(let mut $before = None;)*
                let mut $last = None;
                for (position, written_segment) in positions_and_written_segments {
                    $(if position == $position {
                        $before = Some(parameter_in::<$before>(written_segment)?);
                    })*
                    if position == $last_position {
                        $last = Some(parameter_in::<$last>(written_segment)?);
                    }
                }
                Some(($($before?,)* $last?,))
            }

            #[allow(non_snake_case)]
            fn write_parameter_at(
                ($($before,)* $last,): &Self::Borrowed<'_>,
                position: usize,
                output: &mut impl Write,
            ) -> fmt::Result {
                $(if position == $position {
                    return write!(output, "{}", $before.url_path_segment());
                })*
                if position == $last_position {
                    return write!(output, "{}", $last.url_path_segment());
                }
                Ok(())
            }

            fn write_type_name_of_parameter_at(
                position: usize,
                output: &mut impl Write,
            ) -> fmt::Result {
                $(if position == $position {
                    return output.write_str(type_name::<$before>());
                })*
                if position == $last_position {
                    return output.write_str(type_name::<$last>());
                }
                Ok(())
            }
        }

        a_url_path_takes_up_to_these_parameters!(
            $(($before, $position),)* ($last, $last_position);
            $(($after, $after_position)),*
        );
    };
}

a_url_path_takes_up_to_these_parameters!(; (A, 0), (B, 1), (C, 2), (D, 3));

#[cfg(test)]
mod tests {
    use std::fmt;

    use proptest::prelude::*;

    use super::{UrlPath, UrlPathSegment, UrlPathWithoutATextSegmentThatIsEmptyOrDots};

    const DOCTORS: UrlPath = UrlPath::ROOT.segment("doctors");
    const DOCTOR: UrlPath<(u64,)> = DOCTORS.parameter::<u64>();

    #[test]
    fn a_path_holds_a_text_segment_that_is_empty_or_dots_wherever_that_segment_is() {
        const EMPTY_FIRST: UrlPath = UrlPath::ROOT.segment("").segment("doctors");
        const DOT_LAST: UrlPath = DOCTORS.segment(".");
        const DOTS_BETWEEN: UrlPath = DOCTORS.segment("..").segment("reports");
        const DOTS_BEFORE_A_PARAMETER: UrlPath<(u64,)> = DOCTORS.segment("..").parameter::<u64>();
        const DOTS_AFTER_A_PARAMETER: UrlPath<(u64,)> = DOCTOR.segment("..");

        assert!(EMPTY_FIRST.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOT_LAST.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOTS_BETWEEN.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOTS_BEFORE_A_PARAMETER.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOTS_AFTER_A_PARAMETER.holds_a_text_segment_that_is_empty_or_dots());
    }

    #[test]
    fn a_path_whose_text_segments_are_neither_empty_nor_dots_holds_none_that_is_empty_or_dots() {
        const THREE_DOTS: UrlPath = DOCTORS.segment("...");
        const DOT_AND_MORE: UrlPath<(u64,)> = DOCTOR.segment(".well-known").segment("..7");
        const ONLY_SPACES: UrlPath = DOCTORS.segment("   ");

        assert!(!UrlPath::ROOT.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!DOCTOR.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!THREE_DOTS.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!DOT_AND_MORE.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!ONLY_SPACES.holds_a_text_segment_that_is_empty_or_dots());
    }

    proptest! {
        #[test]
        fn a_path_holds_a_text_segment_that_is_empty_or_dots_only_when_one_of_its_texts_is_one(
            text_or_parameter_of_each_segment in
                prop::collection::vec(prop::option::of("[./a]{0,3}"), 0..6),
        ) {
            let mut path = UrlPath::ROOT;
            for (position, text) in text_or_parameter_of_each_segment.iter().enumerate() {
                path = kept_until_the_tests_end(path).followed_by(match text {
                    Some(text) => UrlPathSegment::Text(text.clone().leak()),
                    None => UrlPathSegment::Parameter { position },
                });
            }

            prop_assert_eq!(
                path.holds_a_text_segment_that_is_empty_or_dots(),
                text_or_parameter_of_each_segment
                    .iter()
                    .any(|text| matches!(text.as_deref(), Some("" | "." | "..")))
            );
        }

        #[test]
        fn a_path_without_a_text_segment_that_is_empty_or_dots_reads_the_text_it_prints(
            text_of_each_segment in prop::collection::vec(any::<String>(), 0..4),
        ) {
            let mut path = UrlPath::ROOT;
            for text in &text_of_each_segment {
                path = kept_until_the_tests_end(path).segment(text.clone().leak());
            }
            prop_assume!(!path.holds_a_text_segment_that_is_empty_or_dots());
            let path = UrlPathWithoutATextSegmentThatIsEmptyOrDots(path);

            let printed = fmt::from_fn(|output| path.write(&(), output)).to_string();

            prop_assert_eq!(path.parameters_in(&printed), Some(()));
        }
    }

    fn kept_until_the_tests_end(path: UrlPath) -> &'static UrlPath {
        Box::leak(Box::new(path))
    }
}
