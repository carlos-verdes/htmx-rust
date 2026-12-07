use std::{
    borrow::Cow,
    fmt::{self, Display, Write},
};

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

use crate::{
    const_list::ConstList,
    url_parameter::{PositionAmongTheParameters, PrintsAParameter, TextWritten},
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
pub(crate) struct PrintedSegment<'formatter, 'buffer> {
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
    pub(crate) fn new(output: &'formatter mut fmt::Formatter<'buffer>) -> Self {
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
