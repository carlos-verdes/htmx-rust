use std::{
    any::type_name,
    borrow::Cow,
    fmt::{self, Display, Write},
    marker::PhantomData,
};

use crate::{
    ResourceUrl,
    url_query::{NamedQueryParameter, PrintedQuery, TextWritten, text_written_for},
};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

/// The pattern of the URLs of a [`ResourceUrl`](crate::ResourceUrl): the segments of their path
/// in order, each one a text or a parameter, and the parameters they write in their query.
/// `Parameters` holds the types of its parameters, in the order they are added, as a tuple.
///
/// A pattern is built in a `const`, one piece after another:
///
/// ```
/// # use htmx_rust::UrlPattern;
/// const DOCTOR: UrlPattern<(u64,)> = UrlPattern::ROOT.segment("doctors").parameter::<u64>();
/// const DOCTORS_OF_A_NAME: UrlPattern<(Option<String>,)> = UrlPattern::ROOT
///     .segment("doctors")
///     .query_parameter::<Option<String>>("name");
/// ```
pub struct UrlPattern<Parameters = ()> {
    segments: Option<UrlPieces<UrlPathSegment>>,
    query_parameters: Option<UrlPieces<NamedQueryParameter>>,
    parameters: PhantomData<fn() -> Parameters>,
}

impl<Parameters> Clone for UrlPattern<Parameters> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Parameters> Copy for UrlPattern<Parameters> {}

impl<Parameters> PartialEq for UrlPattern<Parameters> {
    fn eq(&self, other: &Self) -> bool {
        self.segments == other.segments && self.query_parameters == other.query_parameters
    }
}

impl<Parameters> Eq for UrlPattern<Parameters> {}

impl<Parameters> fmt::Debug for UrlPattern<Parameters> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UrlPattern")
            .field("segments", &self.segments)
            .field("query_parameters", &self.query_parameters)
            .finish()
    }
}

/// The pieces of one kind that a pattern holds, when it holds at least one: the last added, and
/// the ones added before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UrlPieces<Piece: 'static> {
    pub(crate) last: Piece,
    pub(crate) before: Option<&'static UrlPieces<Piece>>,
}

impl<Piece: Copy> UrlPieces<Piece> {
    fn last_first(self) -> impl Iterator<Item = Piece> {
        std::iter::successors(Some(self), |pieces| pieces.before.copied()).map(|pieces| pieces.last)
    }

    fn write_each_in_the_order_added(
        &self,
        write: &mut impl FnMut(Piece) -> fmt::Result,
    ) -> fmt::Result {
        if let Some(before) = self.before {
            before.write_each_in_the_order_added(write)?;
        }
        write(self.last)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UrlPathSegment {
    Text(&'static str),
    Parameter { position: usize },
}

impl UrlPattern {
    /// The pattern of the URL `/`.
    pub const ROOT: Self = Self {
        segments: None,
        query_parameters: None,
        parameters: PhantomData,
    };
}

impl<Parameters: 'static> UrlPattern<Parameters> {
    /// This pattern followed by a segment that is always `text`.
    ///
    /// A URL type whose pattern holds a `text` that is empty, `.` or `..` does not compile once a
    /// URL of it is printed, read or routed: a segment is never one of them
    /// ([`UrlParameter`] says why).
    pub const fn segment(&'static self, text: &'static str) -> Self {
        self.followed_by(UrlPathSegment::Text(text))
    }

    const fn followed_by<ParametersAfter>(
        &'static self,
        last: UrlPathSegment,
    ) -> UrlPattern<ParametersAfter> {
        UrlPattern {
            segments: Some(UrlPieces {
                last,
                before: self.segments.as_ref(),
            }),
            query_parameters: self.query_parameters,
            parameters: PhantomData,
        }
    }

    const fn with_query_parameter<ParametersAfter>(
        &'static self,
        last: NamedQueryParameter,
    ) -> UrlPattern<ParametersAfter> {
        UrlPattern {
            segments: self.segments,
            query_parameters: Some(UrlPieces {
                last,
                before: self.query_parameters.as_ref(),
            }),
            parameters: PhantomData,
        }
    }
}

impl<Parameters> UrlPattern<Parameters> {
    const fn holds_a_text_segment_that_is_empty_or_dots(&self) -> bool {
        let mut segments_not_yet_looked_at = self.segments.as_ref();
        while let Some(UrlPieces { last, before }) = segments_not_yet_looked_at {
            if let UrlPathSegment::Text(text) = last
                && is_empty_or_dots(text)
            {
                return true;
            }
            segments_not_yet_looked_at = *before;
        }
        false
    }

    const fn holds_two_query_parameters_of_one_name(&self) -> bool {
        match &self.query_parameters {
            Some(query_parameters) => query_parameters.hold_two_of_one_name(),
            None => false,
        }
    }
}

/// The pattern of a URL type, which the compiler refuses when it holds a text segment that is
/// empty, `.` or `..`, or two query parameters of one name. A pattern is read, printed and
/// routed only as one of these.
pub(crate) struct UrlPatternTheCompilerAccepts<Parameters>(UrlPattern<Parameters>);

impl<Parameters: UrlParameters> UrlPatternTheCompilerAccepts<Parameters> {
    pub(crate) fn of<Url: ResourceUrl<Parameters = Parameters>>() -> Self {
        const {
            if Url::PATTERN.holds_a_text_segment_that_is_empty_or_dots() {
                panic!(
                    "the pattern of this URL type holds a text segment that is empty, `.` or `..`, which a segment never is"
                );
            }
            if Url::PATTERN.holds_two_query_parameters_of_one_name() {
                panic!(
                    "the pattern of this URL type holds two query parameters of one name, and a URL is read with one text for each name"
                );
            }
        }
        Self(Url::PATTERN)
    }

    /// The parameters written in `path` and in `query`, when they are written as this
    /// pattern says.
    pub(crate) fn parameters_in(&self, path: &str, query: Option<&str>) -> Option<Parameters> {
        let written_segments = path.strip_prefix('/')?;
        let written_query_parameters = self.written_query_parameters(query);
        let Some(segments) = self.0.segments else {
            return if written_segments.is_empty() {
                Parameters::from_written_parameters(written_query_parameters)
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
        Parameters::from_written_parameters(
            segments
                .last_first()
                .zip(written_segments.rsplit('/'))
                .filter_map(|(segment, written_segment)| match segment {
                    UrlPathSegment::Parameter { position } => Some(WrittenParameter {
                        position,
                        text: text_written_as(written_segment),
                    }),
                    UrlPathSegment::Text(_) => None,
                })
                .chain(written_query_parameters),
        )
    }

    /// What `query` writes for each query parameter of this pattern.
    fn written_query_parameters<'query>(
        &self,
        query: Option<&'query str>,
    ) -> impl Iterator<Item = WrittenParameter<'query>> {
        self.0
            .query_parameters
            .into_iter()
            .flat_map(UrlPieces::last_first)
            .map(
                move |NamedQueryParameter { name, position }| WrittenParameter {
                    position,
                    text: match query {
                        Some(query) => text_written_for(name, query),
                        None => TextWritten::Never,
                    },
                },
            )
    }

    /// Writes the path of this pattern with each parameter in its place, and its query after
    /// it.
    pub(crate) fn write(
        &self,
        parameters: &Parameters::Borrowed<'_>,
        output: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        self.write_path(parameters, output)?;
        let Some(query_parameters) = self.0.query_parameters else {
            return Ok(());
        };
        let mut query = PrintedQuery::new(output);
        query_parameters.write_each_in_the_order_added(
            &mut |NamedQueryParameter { name, position }| {
                Parameters::write_parameter_at(parameters, position, query.parameter(name))
            },
        )
    }

    /// Writes the path of this pattern with each parameter in its place.
    pub(crate) fn write_path(
        &self,
        parameters: &Parameters::Borrowed<'_>,
        output: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        self.write_path_with_each_parameter_written_by(output, &|position, output| {
            Parameters::write_parameter_at(parameters, position, PrintedSegment::new(output))
        })
    }
}

impl<Parameters> UrlPatternTheCompilerAccepts<Parameters> {
    /// Writes the path of this pattern with what `write_parameter_at` writes where the
    /// parameter at each position goes, counted from the first.
    pub(crate) fn write_path_with_each_parameter_written_by(
        &self,
        output: &mut fmt::Formatter<'_>,
        write_parameter_at: &impl Fn(usize, &mut fmt::Formatter<'_>) -> fmt::Result,
    ) -> fmt::Result {
        let Some(segments) = &self.0.segments else {
            return output.write_char('/');
        };
        segments.write_each_in_the_order_added(&mut |segment| {
            output.write_char('/')?;
            match segment {
                UrlPathSegment::Text(text) => PrintedSegment::new(output).print(Some(text)),
                UrlPathSegment::Parameter { position } => write_parameter_at(position, output),
            }
        })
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

impl PrintsAParameter for PrintedSegment<'_, '_> {
    fn print(mut self, text: Option<impl Display>) -> fmt::Result {
        if let Some(text) = text {
            write!(self, "{text}")?;
        }
        self.finish()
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

/// The type of a parameter of a URL: it says how a parameter is read from text and how it is
/// printed as text. The text is plain: the library escapes it for the place it goes, a segment
/// of the path or a value of the query.
///
/// A segment is never empty, `.` or `..`: a browser removes `.` and `..` from a link before it
/// asks for it (RFC 3986, section 5.2.4), and reads a link that starts with an empty segment
/// (`//doctors`) as a link to another site. So a path that holds one of them reads as no URL,
/// and a parameter that gives one of them is printed as `%FF`, a segment that reads as no URL:
/// its link finds nothing, and nothing else.
pub trait UrlParameter: Sized + 'static {
    /// The parameter written as `text`, when `text` is one.
    fn from_url_text(text: &str) -> Option<Self>;

    /// What this parameter prints in its place.
    fn url_text(&self) -> impl Display;
}

macro_rules! an_integer_is_a_url_parameter {
    ($($integer:ty),+) => {$(
        impl UrlParameter for $integer {
            fn from_url_text(text: &str) -> Option<Self> {
                text.parse().ok()
            }

            fn url_text(&self) -> impl Display {
                self
            }
        }
    )+};
}

an_integer_is_a_url_parameter!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

impl UrlParameter for String {
    fn from_url_text(text: &str) -> Option<Self> {
        Some(text.to_owned())
    }

    fn url_text(&self) -> impl Display {
        self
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
    fn text_to_write(&self) -> Option<impl Display>;
}

impl<Parameter: UrlParameter> sealed::ParameterOrOptionOfOne for Parameter {}

impl<Parameter: UrlParameter> UrlParameterOrOptionOfOne for Parameter {
    fn from_text_written(text: TextWritten<'_>) -> Option<Self> {
        match text {
            TextWritten::Once(text) => Parameter::from_url_text(&text),
            TextWritten::Never | TextWritten::AsNoUrlWritesIt => None,
        }
    }

    fn text_to_write(&self) -> Option<impl Display> {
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

    fn text_to_write(&self) -> Option<impl Display> {
        self.as_ref().map(Parameter::url_text)
    }
}

const fn is_empty_or_dots(segment: &str) -> bool {
    matches!(segment.as_bytes(), b"" | b"." | b"..")
}

fn unescaped(written_segment: &str) -> Option<Cow<'_, str>> {
    percent_decode_str(written_segment).decode_utf8().ok()
}

/// What a segment written as `written_segment` writes for the parameter that goes there.
fn text_written_as(written_segment: &str) -> TextWritten<'_> {
    match unescaped(written_segment) {
        Some(segment) if !is_empty_or_dots(&segment) => TextWritten::Once(segment),
        _ => TextWritten::AsNoUrlWritesIt,
    }
}

/// What a request writes for the parameter at a position, counted from the first.
pub struct WrittenParameter<'request> {
    pub(crate) position: usize,
    pub(crate) text: TextWritten<'request>,
}

/// Prints one parameter in its place in a URL, escaped for that place.
pub trait PrintsAParameter {
    /// Prints `text`, or what the place shows for a parameter left out.
    fn print(self, text: Option<impl Display>) -> fmt::Result;
}

/// The parameters of a [`UrlPattern`], in order: a tuple of the types of up to four of them.
/// Only the library implements it.
pub trait UrlParameters: sealed::Parameters + Sized + 'static {
    /// The same parameters, borrowed from a URL that holds them.
    type Borrowed<'url>;

    /// The parameters a request writes, when each is written as a URL of the type writes it.
    fn from_written_parameters<'request>(
        written_parameters: impl Iterator<Item = WrittenParameter<'request>>,
    ) -> Option<Self>;

    /// Prints the parameter at `position`, counted from the first.
    fn write_parameter_at(
        parameters: &Self::Borrowed<'_>,
        position: usize,
        output: impl PrintsAParameter,
    ) -> fmt::Result;

    /// Writes the name of the type of the parameter at `position`, counted from the first.
    fn write_type_name_of_parameter_at(position: usize, output: &mut impl Write) -> fmt::Result;
}

mod sealed {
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

    fn write_parameter_at((): &(), _: usize, _: impl PrintsAParameter) -> fmt::Result {
        Ok(())
    }

    fn write_type_name_of_parameter_at(_: usize, _: &mut impl Write) -> fmt::Result {
        Ok(())
    }
}

macro_rules! a_url_pattern_takes_up_to_these_parameters {
    ($(($before:ident, $position:literal)),*;) => {};
    (
        $(($before:ident, $position:literal)),*;
        ($last:ident, $last_position:literal)
        $(, ($after:ident, $after_position:literal))*
    ) => {
        impl<$($before: UrlParameterOrOptionOfOne),*> UrlPattern<($($before,)*)> {
            /// This pattern followed by a segment that holds one more parameter.
            pub const fn parameter<$last: UrlParameter>(
                &'static self,
            ) -> UrlPattern<($($before,)* $last,)> {
                self.followed_by(UrlPathSegment::Parameter {
                    position: $last_position,
                })
            }

            /// This pattern with one more parameter, which its URLs write in their query as
            /// `name`. A URL prints its query parameters after its path, in the order they
            /// are added.
            ///
            /// A URL type whose pattern holds two query parameters of one name does not compile
            /// once a URL of it is printed, read or routed.
            pub const fn query_parameter<$last: UrlParameterOrOptionOfOne>(
                &'static self,
                name: &'static str,
            ) -> UrlPattern<($($before,)* $last,)> {
                self.with_query_parameter(NamedQueryParameter {
                    name,
                    position: $last_position,
                })
            }
        }

        impl<$($before: UrlParameterOrOptionOfOne,)* $last: UrlParameterOrOptionOfOne> sealed::Parameters
            for ($($before,)* $last,)
        {
        }

        impl<$($before: UrlParameterOrOptionOfOne,)* $last: UrlParameterOrOptionOfOne> UrlParameters
            for ($($before,)* $last,)
        {
            type Borrowed<'url> = ($(&'url $before,)* &'url $last,);

            #[allow(non_snake_case)]
            fn from_written_parameters<'request>(
                written_parameters: impl Iterator<Item = WrittenParameter<'request>>,
            ) -> Option<Self> {
                $(let mut $before = None;)*
                let mut $last = None;
                for WrittenParameter { position, text } in written_parameters {
                    $(if position == $position {
                        $before = Some($before::from_text_written(text)?);
                    } else)*
                    if position == $last_position {
                        $last = Some($last::from_text_written(text)?);
                    }
                }
                Some(($($before?,)* $last?,))
            }

            #[allow(non_snake_case)]
            fn write_parameter_at(
                ($($before,)* $last,): &Self::Borrowed<'_>,
                position: usize,
                output: impl PrintsAParameter,
            ) -> fmt::Result {
                $(if position == $position {
                    return output.print($before.text_to_write());
                })*
                if position == $last_position {
                    return output.print($last.text_to_write());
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

        a_url_pattern_takes_up_to_these_parameters!(
            $(($before, $position),)* ($last, $last_position);
            $(($after, $after_position)),*
        );
    };
}

a_url_pattern_takes_up_to_these_parameters!(; (A, 0), (B, 1), (C, 2), (D, 3));

#[cfg(test)]
mod tests {
    use std::fmt;

    use proptest::prelude::*;

    use super::{UrlPathSegment, UrlPattern, UrlPatternTheCompilerAccepts};

    const DOCTORS: UrlPattern = UrlPattern::ROOT.segment("doctors");
    const DOCTOR: UrlPattern<(u64,)> = DOCTORS.parameter::<u64>();

    #[test]
    fn a_pattern_holds_a_text_segment_that_is_empty_or_dots_wherever_that_segment_is() {
        const EMPTY_FIRST: UrlPattern = UrlPattern::ROOT.segment("").segment("doctors");
        const DOT_LAST: UrlPattern = DOCTORS.segment(".");
        const DOTS_BETWEEN: UrlPattern = DOCTORS.segment("..").segment("reports");
        const DOTS_BEFORE_A_PARAMETER: UrlPattern<(u64,)> =
            DOCTORS.segment("..").parameter::<u64>();
        const DOTS_AFTER_A_PARAMETER: UrlPattern<(u64,)> = DOCTOR.segment("..");

        assert!(EMPTY_FIRST.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOT_LAST.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOTS_BETWEEN.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOTS_BEFORE_A_PARAMETER.holds_a_text_segment_that_is_empty_or_dots());
        assert!(DOTS_AFTER_A_PARAMETER.holds_a_text_segment_that_is_empty_or_dots());
    }

    #[test]
    fn a_pattern_whose_text_segments_are_neither_empty_nor_dots_holds_none_that_is_empty_or_dots() {
        const THREE_DOTS: UrlPattern = DOCTORS.segment("...");
        const DOT_AND_MORE: UrlPattern<(u64,)> = DOCTOR.segment(".well-known").segment("..7");
        const ONLY_SPACES: UrlPattern = DOCTORS.segment("   ");

        assert!(!UrlPattern::ROOT.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!DOCTOR.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!THREE_DOTS.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!DOT_AND_MORE.holds_a_text_segment_that_is_empty_or_dots());
        assert!(!ONLY_SPACES.holds_a_text_segment_that_is_empty_or_dots());
    }

    proptest! {
        #[test]
        fn a_pattern_holds_a_text_segment_that_is_empty_or_dots_only_when_one_of_its_texts_is_one(
            text_or_parameter_of_each_segment in
                prop::collection::vec(prop::option::of("[./a]{0,3}"), 0..6),
        ) {
            let mut pattern = UrlPattern::ROOT;
            for (position, text) in text_or_parameter_of_each_segment.iter().enumerate() {
                pattern = kept_until_the_tests_end(pattern).followed_by(match text {
                    Some(text) => UrlPathSegment::Text(text.clone().leak()),
                    None => UrlPathSegment::Parameter { position },
                });
            }

            prop_assert_eq!(
                pattern.holds_a_text_segment_that_is_empty_or_dots(),
                text_or_parameter_of_each_segment
                    .iter()
                    .any(|text| matches!(text.as_deref(), Some("" | "." | "..")))
            );
        }

        #[test]
        fn a_pattern_without_a_text_segment_that_is_empty_or_dots_reads_the_text_it_prints(
            text_of_each_segment in prop::collection::vec(any::<String>(), 0..4),
        ) {
            let mut pattern = UrlPattern::ROOT;
            for text in &text_of_each_segment {
                pattern = kept_until_the_tests_end(pattern).segment(text.clone().leak());
            }
            prop_assume!(!pattern.holds_a_text_segment_that_is_empty_or_dots());
            let pattern = UrlPatternTheCompilerAccepts(pattern);

            let printed = fmt::from_fn(|output| pattern.write(&(), output)).to_string();

            prop_assert_eq!(pattern.parameters_in(&printed, None), Some(()));
        }
    }

    fn kept_until_the_tests_end(pattern: UrlPattern) -> &'static UrlPattern {
        Box::leak(Box::new(pattern))
    }
}
