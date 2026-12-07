use std::{
    borrow::Cow,
    fmt::{self, Display, Write},
};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

use crate::url_path::PrintsAParameter;

/// The query parameters of a path that has at least one: the last, and the ones before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UrlQueryParameterNames {
    pub(crate) last: UrlQueryParameterName,
    pub(crate) before: Option<&'static UrlQueryParameterNames>,
}

/// The name a query writes a parameter with, and the position of that parameter among the
/// parameters of its URL type, counted from the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UrlQueryParameterName {
    pub(crate) name: &'static str,
    pub(crate) position: usize,
}

impl UrlQueryParameterNames {
    pub(crate) fn last_first(self) -> impl Iterator<Item = UrlQueryParameterName> {
        std::iter::successors(Some(self), |names| names.before.copied()).map(|names| names.last)
    }

    pub(crate) fn write_each_in_the_order_added(
        &self,
        write: &mut impl FnMut(UrlQueryParameterName) -> fmt::Result,
    ) -> fmt::Result {
        if let Some(before) = self.before {
            before.write_each_in_the_order_added(write)?;
        }
        write(self.last)
    }

    pub(crate) const fn holds_two_of_one_name(&self) -> bool {
        let mut names_not_yet_looked_at = Some(self);
        while let Some(UrlQueryParameterNames { last, before }) = names_not_yet_looked_at {
            let mut names_before = *before;
            while let Some(earlier) = names_before {
                if are_the_same_text(last.name, earlier.last.name) {
                    return true;
                }
                names_before = earlier.before;
            }
            names_not_yet_looked_at = *before;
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

/// What `query` writes for the parameter named `name`.
pub(crate) fn text_written_for<'query>(name: &str, query: &'query str) -> TextWritten<'query> {
    let mut text_written = TextWritten::Never;
    for name_and_value in query.split('&').filter(|written| !written.is_empty()) {
        let (written_name, written_value) = name_and_value
            .split_once('=')
            .unwrap_or((name_and_value, ""));
        if unescaped_as_a_form_sends_it(written_name).as_deref() != Some(name) {
            continue;
        }
        text_written = match (text_written, unescaped_as_a_form_sends_it(written_value)) {
            (TextWritten::Never, Some(text)) => TextWritten::Once(text),
            _ => return TextWritten::AsNoUrlWritesIt,
        };
    }
    text_written
}

/// What a query writes for one parameter.
pub(crate) enum TextWritten<'query> {
    Never,
    Once(Cow<'query, str>),
    /// More than once, or as what is not text.
    AsNoUrlWritesIt,
}

fn unescaped_as_a_form_sends_it(written: &str) -> Option<Cow<'_, str>> {
    if !written.contains('+') {
        return percent_decode_str(written).decode_utf8().ok();
    }
    let with_each_plus_as_the_space_it_is = written.replace('+', " ");
    percent_decode_str(&with_each_plus_as_the_space_it_is)
        .decode_utf8()
        .ok()
        .map(|text| Cow::Owned(text.into_owned()))
}

/// Every character but the ones a form sends as they are (`application/x-www-form-urlencoded`
/// in the URL standard of the WHATWG).
const NOT_SENT_AS_IT_IS_BY_A_FORM: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'*')
    .remove(b'-')
    .remove(b'.')
    .remove(b'_');

const ESCAPED_SPACE: &str = "%20";
const SPACE_AS_A_FORM_SENDS_IT: &str = "+";

/// The query of a URL while it is printed: `?` goes before its first parameter and `&` before
/// each of the others, so a URL that prints no parameter prints no query.
pub(crate) struct PrintedQuery<'formatter, 'buffer> {
    output: &'formatter mut fmt::Formatter<'buffer>,
    holds_a_parameter: bool,
}

impl<'formatter, 'buffer> PrintedQuery<'formatter, 'buffer> {
    pub(crate) fn new(output: &'formatter mut fmt::Formatter<'buffer>) -> Self {
        Self {
            output,
            holds_a_parameter: false,
        }
    }

    pub(crate) fn parameter<'query>(
        &'query mut self,
        name: &'static str,
    ) -> PrintedQueryParameter<'query, 'formatter, 'buffer> {
        PrintedQueryParameter { query: self, name }
    }
}

/// Writes one parameter of a query as a form sends it, or nothing when the parameter has no
/// text.
pub(crate) struct PrintedQueryParameter<'query, 'formatter, 'buffer> {
    query: &'query mut PrintedQuery<'formatter, 'buffer>,
    name: &'static str,
}

impl PrintsAParameter for PrintedQueryParameter<'_, '_, '_> {
    fn print(self, text: Option<impl Display>) -> fmt::Result {
        let Some(text) = text else {
            return Ok(());
        };
        let PrintedQuery {
            output,
            holds_a_parameter,
        } = self.query;
        output.write_char(if *holds_a_parameter { '&' } else { '?' })?;
        *holds_a_parameter = true;
        EscapedAsAFormSendsIt(output).write_str(self.name)?;
        output.write_char('=')?;
        write!(EscapedAsAFormSendsIt(output), "{text}")
    }
}

struct EscapedAsAFormSendsIt<'formatter, 'buffer>(&'formatter mut fmt::Formatter<'buffer>);

impl Write for EscapedAsAFormSendsIt<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        utf8_percent_encode(text, NOT_SENT_AS_IT_IS_BY_A_FORM).try_for_each(|escaped| {
            self.0.write_str(if escaped == ESCAPED_SPACE {
                SPACE_AS_A_FORM_SENDS_IT
            } else {
                escaped
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use proptest::prelude::*;

    use super::{TextWritten, UrlQueryParameterName, UrlQueryParameterNames, text_written_for};

    fn names(names: &[&'static str]) -> Option<UrlQueryParameterNames> {
        names
            .iter()
            .enumerate()
            .fold(None, |before, (position, name)| {
                Some(UrlQueryParameterNames {
                    last: UrlQueryParameterName { name, position },
                    before: before.map(|before| &*Box::leak(Box::new(before))),
                })
            })
    }

    proptest! {
        #[test]
        fn names_hold_two_of_one_name_only_when_two_of_them_are_the_same_text(
            names_in_order in prop::collection::vec("[ab]{0,2}", 1..5),
        ) {
            let different_names = names_in_order.iter().collect::<HashSet<_>>();
            let names_kept_until_the_tests_end = names_in_order
                .iter()
                .map(|name| &*name.clone().leak())
                .collect::<Vec<&'static str>>();

            prop_assert_eq!(
                names(&names_kept_until_the_tests_end)
                    .is_some_and(|names| names.holds_two_of_one_name()),
                different_names.len() < names_in_order.len()
            );
        }

        #[test]
        fn a_query_writes_nothing_for_a_name_it_does_not_hold(
            query in "([a-c]{1,2}(=[a-c%+]{0,3})?&){0,4}",
        ) {
            prop_assert!(matches!(text_written_for("name", &query), TextWritten::Never));
        }
    }
}
