use std::{
    borrow::Cow,
    fmt::{self, Display, Write},
};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

use crate::{
    const_list::ConstList,
    url_parameter::{PositionAmongTheParameters, PrintsAParameter, TextWritten},
};

/// The query parameters of a pattern that has at least one, in the order they are added.
pub(crate) type NamedQueryParameters = ConstList<NamedQueryParameter>;

/// A parameter a URL writes in its query: the name it is written with, and its position among
/// the parameters of its URL type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NamedQueryParameter {
    pub(crate) name: &'static str,
    pub(crate) position: PositionAmongTheParameters,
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
    use proptest::prelude::*;

    use super::text_written_for;
    use crate::url_parameter::TextWritten;

    proptest! {
        #[test]
        fn a_query_writes_nothing_for_a_name_it_does_not_hold(
            query in "([a-c]{1,2}(=[a-c%+]{0,3})?&){0,4}",
        ) {
            prop_assert!(matches!(text_written_for("name", &query), TextWritten::Never));
        }
    }
}
