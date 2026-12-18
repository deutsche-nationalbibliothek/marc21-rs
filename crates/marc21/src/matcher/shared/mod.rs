pub(crate) use operator::*;
pub(crate) use quantifier::*;
pub(crate) use value::*;
use winnow::ascii::{multispace0, multispace1};
use winnow::combinator::{
    alt, delimited, opt, preceded, repeat, separated_pair, terminated,
};
use winnow::error::ParserError;
use winnow::prelude::*;
use winnow::stream::{AsChar, Stream, StreamIsPartial};
use winnow::token::one_of;

mod operator;
mod quantifier;
mod value;

// A subfield code is either a ASCII lowercase ('a'-'z') or a numeric
// character ('0'-'9').
pub(crate) const SUBFIELD_CODES: &[u8; 36] =
    b"abcdefghijklmnopqrstuvwxyz0123456789";

pub(crate) fn ws0<I, O, E: ParserError<I>, F>(
    mut inner: F,
) -> impl Parser<I, O, E>
where
    I: Stream + StreamIsPartial,
    <I as Stream>::Token: AsChar + Clone,
    F: Parser<I, O, E>,
{
    move |i: &mut I| {
        let _ = multispace0.parse_next(i)?;
        let o = inner.parse_next(i);
        let _ = multispace0.parse_next(i)?;
        o
    }
}

pub(crate) fn ws1<I, O, E: ParserError<I>, F>(
    mut inner: F,
) -> impl Parser<I, O, E>
where
    I: Stream + StreamIsPartial,
    <I as Stream>::Token: AsChar + Clone,
    F: Parser<I, O, E>,
{
    move |i: &mut I| {
        let _ = multispace1.parse_next(i)?;
        let o = inner.parse_next(i);
        let _ = multispace1.parse_next(i)?;
        o
    }
}

pub(crate) fn parse_usize(i: &mut &[u8]) -> ModalResult<usize> {
    repeat(1..10, one_of(AsChar::is_dec_digit))
        .fold(|| 0u64, |acc, i| acc * 10 + ((i - b'0') as u64))
        .try_map(usize::try_from)
        .parse_next(i)
}

pub(crate) fn parse_identifier(i: &mut &[u8]) -> ModalResult<String> {
    alt((
        repeat(1.., one_of(|c: u8| c.is_alphanum() || c == b'_')),
        delimited(
            opt('`'),
            repeat(1.., one_of(|c: u8| c.is_alphanum() || c == b'_')),
            opt('`'),
        ),
    ))
    .try_map(String::from_utf8)
    .parse_next(i)
}

fn parse_code_class_range(i: &mut &[u8]) -> ModalResult<Vec<u8>> {
    alt((
        separated_pair(
            one_of(|b: u8| b.is_ascii_digit()),
            b'-',
            one_of(|b: u8| b.is_ascii_digit()),
        ),
        separated_pair(
            one_of(|b: u8| b.is_ascii_lowercase()),
            b'-',
            one_of(|b: u8| b.is_ascii_lowercase()),
        ),
    ))
    .verify(|(min, max)| min < max)
    .map(|(min, max)| (min..=max).collect())
    .parse_next(i)
}

fn parse_code_class(i: &mut &[u8]) -> ModalResult<Vec<u8>> {
    delimited(
        '[',
        (
            opt(b'^').map(|value| value.is_some()),
            repeat(
                1..,
                alt((
                    parse_code_class_range,
                    one_of(AsChar::is_alphanum)
                        .map(|code: u8| vec![code]),
                )),
            ),
        ),
        ']',
    )
    .map(|(negated, codes): (bool, Vec<_>)| {
        let mut codes: Vec<u8> = codes.into_iter().flatten().collect();
        codes.sort_unstable();
        codes.dedup();

        if negated {
            SUBFIELD_CODES
                .iter()
                .filter(|code| !codes.contains(code))
                .copied()
                .collect()
        } else {
            codes
        }
    })
    .parse_next(i)
}

pub(crate) fn parse_codes(i: &mut &[u8]) -> ModalResult<Vec<u8>> {
    alt((
        one_of(AsChar::is_alphanum).map(|code| vec![code]),
        parse_code_class,
        b'*'.value(
            (b'0'..=b'9')
                .chain(b'a'..=b'z')
                .chain(b'A'..=b'Z')
                .collect::<Vec<u8>>(),
        ),
    ))
    .parse_next(i)
}

pub(crate) fn parse_range(
    i: &mut &[u8],
) -> ModalResult<(Option<usize>, Option<usize>)> {
    delimited(
        '[',
        alt((
            separated_pair(parse_usize, ':', parse_usize)
                .map(|(start, end)| (Some(start), Some(end))),
            preceded(':', parse_usize).map(|end| (None, Some(end))),
            terminated(parse_usize, ':')
                .map(|start| (Some(start), None)),
            parse_usize.map(|start| (Some(start), Some(start + 1))),
        )),
        ']',
    )
    .parse_next(i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::TestResult;

    #[test]
    fn test_parse_codes() -> TestResult {
        macro_rules! parse_success {
            ($i:expr, $o:expr) => {
                assert_eq!(
                    parse_codes.parse($i.as_bytes()).unwrap(),
                    $o
                );
            };
        }

        parse_success!("a", vec![b'a']);
        parse_success!("[ab]", vec![b'a', b'b']);
        parse_success!("[aba]", vec![b'a', b'b']);
        parse_success!(
            "*",
            (b'0'..=b'9')
                .chain(b'a'..=b'z')
                .chain(b'A'..=b'Z')
                .collect::<Vec<_>>()
        );

        parse_success!("[a-c]", vec![b'a', b'b', b'c']);
        parse_success!("[3-5]", vec![b'3', b'4', b'5']);
        parse_success!("[0a-c]", vec![b'0', b'a', b'b', b'c']);
        parse_success!(
            "[a-c4-8]",
            (b'4'..=b'8').chain(b'a'..=b'c').collect::<Vec<_>>()
        );

        Ok(())
    }

    #[test]
    fn test_parse_code_class() -> TestResult {
        macro_rules! parse_success {
            ($i:expr, $codes:expr) => {
                assert_eq!(
                    parse_code_class.parse($i.as_bytes()).unwrap(),
                    $codes
                );
            };
        }

        parse_success!("[abc]", vec![b'a', b'b', b'c']);
        parse_success!("[abca-c]", vec![b'a', b'b', b'c']);
        parse_success!("[a-c]", vec![b'a', b'b', b'c']);
        parse_success!("[a-cd]", vec![b'a', b'b', b'c', b'd']);
        parse_success!("[^a-z]", b"0123456789");
        parse_success!("[^a-zabc]", b"0123456789");
        parse_success!("[^a-z4-7]", b"012389");
        parse_success!("[^a-z0-9]", b"");

        assert!(parse_code_class.parse(b"[a-a]").is_err());
        assert!(parse_code_class.parse(b"[^]").is_err());
        assert!(parse_code_class.parse(b"[]").is_err());

        Ok(())
    }

    #[test]
    fn test_parse_code_class_range() -> TestResult {
        macro_rules! parse_success {
            ($i:expr, $codes:expr) => {
                assert_eq!(
                    parse_code_class_range
                        .parse($i.as_bytes())
                        .unwrap(),
                    $codes
                );
            };
        }

        parse_success!("a-z", b"abcdefghijklmnopqrstuvwxyz");
        parse_success!("0-9", b"0123456789");
        parse_success!("a-f", b"abcdef");
        parse_success!("0-3", b"0123");

        assert!(parse_code_class_range.parse(b"d-d").is_err());
        assert!(parse_code_class_range.parse(b"A-C").is_err());
        assert!(parse_code_class_range.parse(b"d-a").is_err());

        Ok(())
    }
}
