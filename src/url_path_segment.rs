use std::borrow::Cow;

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

use crate::{
    const_list::ConstList,
    url_parameter::{PositionAmongTheParameters, PrintsAParameter, TextWritten, UrlParameterText},
};

/// The segments of the path of a pattern that has at least one, in the order they are added.
pub(crate) type UrlPathSegments = ConstList<UrlPathSegment>;

/// A segment of the path of a pattern: a text every URL of the type writes, or a parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UrlPathSegment {
    Text(&'static str),
    Parameter {
        position: PositionAmongTheParameters,
    },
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
pub(crate) struct PrintedSegment<'printed>(pub(crate) &'printed mut String);

impl PrintedSegment<'_> {
    pub(crate) fn print_text(self, text: &str) {
        if is_empty_or_dots(text) {
            self.0.push_str(SEGMENT_THAT_READS_AS_NO_URL);
        } else {
            self.0
                .extend(utf8_percent_encode(text, NOT_A_SEGMENT_CHARACTER));
        }
    }
}

impl PrintsAParameter for PrintedSegment<'_> {
    fn print(self, text: Option<UrlParameterText<'_>>) {
        match text {
            Some(text) => text.read_by(|text| self.print_text(text)),
            None => self.print_text(""),
        }
    }
}

pub(crate) const fn is_empty_or_dots(segment: &str) -> bool {
    matches!(segment.as_bytes(), b"" | b"." | b"..")
}

pub(crate) fn unescaped(written_segment: &str) -> Option<Cow<'_, str>> {
    percent_decode_str(written_segment).decode_utf8().ok()
}

/// What a segment written as `written_segment` writes for the parameter that goes there.
pub(crate) fn text_written_as(written_segment: &str) -> TextWritten<'_> {
    match unescaped(written_segment) {
        Some(segment) if !is_empty_or_dots(&segment) => TextWritten::Once(segment),
        _ => TextWritten::AsNoUrlWritesIt,
    }
}
