use std::{
    any::type_name,
    fmt::{self, Write},
    marker::PhantomData,
};

use crate::{
    ResourceUrl,
    url_parameter::{
        PositionAmongTheParameters, PrintsAParameter, TextWritten, UrlParameter,
        UrlParameterOrOptionOfOne, UrlParameters, WrittenParameter, sealed,
    },
    url_path_segment::{
        PrintedSegment, UrlPathSegment, is_empty_or_dots, text_written_as, unescaped,
    },
    url_query::{NamedQueryParameter, PrintedQuery, text_written_for},
};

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
    segments: Option<ConstList<UrlPathSegment>>,
    query_parameters: Option<ConstList<NamedQueryParameter>>,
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

/// A list of at least one item that a `const` can build, which a `Vec` cannot be: its last
/// item, and the list of the items added before it. A pattern holds its segments in one and its
/// query parameters in another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConstList<Item: 'static> {
    pub(crate) last: Item,
    pub(crate) before: Option<&'static ConstList<Item>>,
}

impl<Item: Copy> ConstList<Item> {
    fn last_first(self) -> impl Iterator<Item = Item> {
        std::iter::successors(Some(self), |list| list.before.copied()).map(|list| list.last)
    }

    fn write_each_in_the_order_added(
        &self,
        write: &mut impl FnMut(Item) -> fmt::Result,
    ) -> fmt::Result {
        if let Some(before) = self.before {
            before.write_each_in_the_order_added(write)?;
        }
        write(self.last)
    }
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
            segments: Some(ConstList {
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
            query_parameters: Some(ConstList {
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
        while let Some(ConstList { last, before }) = segments_not_yet_looked_at {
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

impl ConstList<NamedQueryParameter> {
    const fn hold_two_of_one_name(&self) -> bool {
        let mut parameters_not_yet_looked_at = Some(self);
        while let Some(ConstList { last, before }) = parameters_not_yet_looked_at {
            let mut parameters_before = *before;
            while let Some(earlier) = parameters_before {
                if are_the_same_text(last.name, earlier.last.name) {
                    return true;
                }
                parameters_before = earlier.before;
            }
            parameters_not_yet_looked_at = *before;
        }
        false
    }
}

const fn are_the_same_text(one: &str, other: &str) -> bool {
    let mut one = one.as_bytes();
    let mut other = other.as_bytes();
    loop {
        match (one, other) {
            ([], []) => return true,
            ([first_of_one, rest_of_one @ ..], [first_of_other, rest_of_other @ ..])
                if *first_of_one == *first_of_other =>
            {
                one = rest_of_one;
                other = rest_of_other;
            }
            _ => return false,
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
            if Url::URL_PATTERN.holds_a_text_segment_that_is_empty_or_dots() {
                panic!(
                    "the pattern of this URL type holds a text segment that is empty, `.` or `..`, which a segment never is"
                );
            }
            if Url::URL_PATTERN.holds_two_query_parameters_of_one_name() {
                panic!(
                    "the pattern of this URL type holds two query parameters of one name, and a URL is read with one text for each name"
                );
            }
        }
        Self(Url::URL_PATTERN)
    }

    /// The parameters written in `path` and in `query`, when they are written as this
    /// pattern says.
    pub(crate) fn parameters_in(&self, path: &str, query: Option<&str>) -> Option<Parameters> {
        Parameters::from_written_parameters(
            self.written_path_parameters(path)?
                .chain(self.written_query_parameters(query)),
        )
    }

    /// What `path` writes for each parameter of a segment of this pattern, when `path` has the
    /// segments of this pattern and writes each text segment as this pattern does.
    fn written_path_parameters<'path>(
        &self,
        path: &'path str,
    ) -> Option<impl Iterator<Item = WrittenParameter<'path>>> {
        let written_segments = path.strip_prefix('/')?;
        let segments = self.0.segments;
        let segments_last_first = move || segments.into_iter().flat_map(ConstList::last_first);
        let written_last_first = move || {
            Some(written_segments)
                .filter(|written| segments.is_some() || !written.is_empty())
                .into_iter()
                .flat_map(|written| written.rsplit('/'))
        };
        let mut written_not_yet_compared = written_last_first();
        for segment in segments_last_first() {
            let written_segment = written_not_yet_compared.next()?;
            if let UrlPathSegment::Text(text) = segment
                && unescaped(written_segment)? != text
            {
                return None;
            }
        }
        if written_not_yet_compared.next().is_some() {
            return None;
        }
        Some(segments_last_first().zip(written_last_first()).filter_map(
            |(segment, written_segment)| match segment {
                UrlPathSegment::Parameter { position } => Some(WrittenParameter {
                    position,
                    text: text_written_as(written_segment),
                }),
                UrlPathSegment::Text(_) => None,
            },
        ))
    }

    /// What `query` writes for each query parameter of this pattern.
    fn written_query_parameters<'query>(
        &self,
        query: Option<&'query str>,
    ) -> impl Iterator<Item = WrittenParameter<'query>> {
        self.0
            .query_parameters
            .into_iter()
            .flat_map(ConstList::last_first)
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
        self.write_path_with_each_parameter_written_by(output, &mut |position, output| {
            Parameters::write_parameter_at(parameters, position, PrintedSegment::new(output))
        })
    }
}

impl<Parameters> UrlPatternTheCompilerAccepts<Parameters> {
    /// Writes the path of this pattern with what `write_parameter_at` writes where the
    /// parameter at each position goes.
    pub(crate) fn write_path_with_each_parameter_written_by(
        &self,
        output: &mut fmt::Formatter<'_>,
        write_parameter_at: &mut impl FnMut(
            PositionAmongTheParameters,
            &mut fmt::Formatter<'_>,
        ) -> fmt::Result,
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
                    position: PositionAmongTheParameters($last_position),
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
                    position: PositionAmongTheParameters($last_position),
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
                    $(if position == PositionAmongTheParameters($position) {
                        $before = Some($before::from_text_written(text)?);
                    } else)*
                    if position == PositionAmongTheParameters($last_position) {
                        $last = Some($last::from_text_written(text)?);
                    }
                }
                Some(($($before?,)* $last?,))
            }

            #[allow(non_snake_case)]
            fn write_parameter_at(
                ($($before,)* $last,): &Self::Borrowed<'_>,
                position: PositionAmongTheParameters,
                output: impl PrintsAParameter,
            ) -> fmt::Result {
                $(if position == PositionAmongTheParameters($position) {
                    return output.print($before.text_to_write());
                })*
                if position == PositionAmongTheParameters($last_position) {
                    return output.print($last.text_to_write());
                }
                Ok(())
            }

            fn write_type_name_of_parameter_at(
                position: PositionAmongTheParameters,
                output: &mut impl Write,
            ) -> fmt::Result {
                $(if position == PositionAmongTheParameters($position) {
                    return output.write_str(type_name::<$before>());
                })*
                if position == PositionAmongTheParameters($last_position) {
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
    use std::{collections::HashSet, fmt};

    use proptest::prelude::*;

    use super::{
        NamedQueryParameter, PositionAmongTheParameters, UrlPathSegment, UrlPattern,
        UrlPatternTheCompilerAccepts,
    };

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
        fn a_pattern_holds_two_query_parameters_of_one_name_only_when_two_of_their_names_are_the_same_text(
            names_in_order in prop::collection::vec("[ab]{0,2}", 0..5),
        ) {
            let mut pattern = UrlPattern::ROOT;
            for (position, name) in names_in_order.iter().enumerate() {
                pattern = kept_until_the_tests_end(pattern).with_query_parameter(NamedQueryParameter {
                    name: name.clone().leak(),
                    position: PositionAmongTheParameters(position),
                });
            }
            let different_names = names_in_order.iter().collect::<HashSet<_>>();

            prop_assert_eq!(
                pattern.holds_two_query_parameters_of_one_name(),
                different_names.len() < names_in_order.len()
            );
        }

        #[test]
        fn a_pattern_holds_a_text_segment_that_is_empty_or_dots_only_when_one_of_its_texts_is_one(
            text_or_parameter_of_each_segment in
                prop::collection::vec(prop::option::of("[./a]{0,3}"), 0..6),
        ) {
            let mut pattern = UrlPattern::ROOT;
            for (position, text) in text_or_parameter_of_each_segment.iter().enumerate() {
                pattern = kept_until_the_tests_end(pattern).followed_by(match text {
                    Some(text) => UrlPathSegment::Text(text.clone().leak()),
                    None => UrlPathSegment::Parameter {
                        position: PositionAmongTheParameters(position),
                    },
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
