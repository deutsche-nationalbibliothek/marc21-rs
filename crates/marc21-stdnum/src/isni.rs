use std::fmt::{self, Display};
use std::str::FromStr;

use arrayvec::ArrayVec;

/// Well-known, valid prefixes that may precede an ISNI. At this point,
/// it does not seem advisable to support all possible variants.
const PREFIXES: [&[u8]; 3] =
    [b"ISNI ", b"(isni)", b"https://isni.org/isni/"];

/// An International Standard Name Identifier (ISNI).
#[derive(Debug, PartialEq)]
pub struct Isni {
    /// An ISNI consists of 16 digits, the first 15 of which are
    /// decimal numbers (ASCII digits), and the last digit is a check
    /// digit (ASCII digit or 'X').
    ///
    /// The individual digits of an ISNI are stored as a fixed-length
    /// ArrayVec. The individual digits are not converted into their
    /// numerical values in order to ensure fast conversion to a
    /// string.
    ///
    /// It is guaranteed that the first fifteen digits will always be
    /// in the range from `0` (U+0030) to `9` (U+0039) and that the
    /// last position will contain a valid check character from `0`
    /// (U+0030) to `9` (U+0039) or `X` (U+0058
    pub(crate) digits: ArrayVec<u8, 16>,
}

impl Isni {
    /// Creates a new ISNI from a byte slice.
    ///
    /// # Example
    ///
    /// ```rust
    /// use isni::Isni;
    ///
    /// let _isni = Isni::new(b"0000000121442113")?;
    /// let _isni = Isni::new(b"ISNI 0000 0001 2144 2113")?;
    /// let _isni = Isni::new(b"(isni)0000000121442113")?;
    /// let _isni = Isni::new(b"https://isni.org/isni/0000000121442113")?;
    ///
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn new<I: AsRef<[u8]>>(
        input: I,
    ) -> Result<Self, ParseIsniError> {
        Parser::new(&input).with_prefixes(&PREFIXES).parse()
    }

    /// This function verifies the validity of the provided ISNI by
    /// checking the check character in the last position.
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn validate(&self) -> Result<(), ParseIsniError> {
        let total = self.digits[0..15]
            .iter()
            .fold(0u64, |acc, i| (acc + ((*i - b'0') as u64)) * 2);

        let check_digit = match (12 - (total % 11) as u8) % 11 {
            10 => b'X',
            v => v + b'0',
        };

        if check_digit != self.digits[15] {
            return Err(ParseIsniError {
                kind: ErrorKind::CheckDigit {
                    actual: self.digits[15],
                    expected: check_digit,
                },
            });
        }

        Ok(())
    }
}

impl Display for Isni {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            // SAFETY: The digits of an ISNI are guaranteed to be from
            // the ASCII character set and can therefore be safely
            // interpreted as a Unicode string without validation.
            unsafe { str::from_utf8_unchecked(&self.digits) }
        )
    }
}

impl FromStr for Isni {
    type Err = ParseIsniError;

    /// Parses an ISNI from a string slice.
    ///
    /// # Example
    ///
    /// ```rust
    /// use std::str::FromStr;
    ///
    /// use isni::Isni;
    ///
    /// let _isni: Isni = "ISNI 0000 0001 2144 2113".parse()?;
    /// let _isni = Isni::from_str("0000000121442113")?;
    ///
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Parser::new(&s).with_prefixes(&PREFIXES).parse()
    }
}

impl AsRef<[u8]> for Isni {
    fn as_ref(&self) -> &[u8] {
        &self.digits
    }
}

/// An error that can occur when parsing an ISNI.
#[derive(Debug, PartialEq)]
pub struct ParseIsniError {
    pub(crate) kind: ErrorKind,
}

impl std::error::Error for ParseIsniError {}

impl Display for ParseIsniError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use ErrorKind::*;
        match self.kind {
            CheckDigit { expected, actual } => write!(
                f,
                "expected the check digit to equal `{expected}`, \
                 but got `{actual}`"
            ),
            Digit { value, position } => write!(
                f,
                "expected ASCII digit at position {position}, \
                but got `{value}`"
            ),
            EndOfInput { position } => write!(
                f,
                "expected value at position {position}, \
                but found end of input",
            ),
            Length { len } => {
                write!(
                    f,
                    "expected end of input, but `{len}` bytes remaining"
                )
            }
            Separator { expected, actual } => write!(
                f,
                "expected separator `{expected}`, but got `{actual}`"
            ),
        }
    }
}

/// The underlying kind of a [`Error`].
#[derive(Debug, PartialEq)]
pub(crate) enum ErrorKind {
    // An invalid check character
    CheckDigit { expected: u8, actual: u8 },
    // An invalid digit
    Digit { value: u8, position: usize },
    // The input is too small
    EndOfInput { position: usize },
    // The input too long
    Length { len: usize },
    // A missing separator
    Separator { expected: u8, actual: u8 },
}

pub(crate) struct Parser<'a, 'b> {
    input: &'a [u8],
    separator: Option<u8>,
    prefixes: &'b [&'b [u8]],
    position: usize,
}

impl<'a, 'b> Parser<'a, 'b> {
    /// Creates a new ISNI parser.
    pub(crate) fn new<I: AsRef<[u8]> + ?Sized>(
        input: &'a I,
    ) -> Parser<'a, 'b> {
        Parser {
            input: input.as_ref(),
            separator: None,
            prefixes: &[],
            position: 0,
        }
    }

    pub(crate) fn with_prefixes(
        self,
        prefixes: &'b [&'b [u8]],
    ) -> Parser<'a, 'b> {
        Parser { prefixes, ..self }
    }

    pub(crate) fn with_separator(
        self,
        separator: u8,
    ) -> Parser<'a, 'b> {
        Self {
            separator: Some(separator),
            ..self
        }
    }

    /// Parses the input and returns an ISNI if successful; otherwise,
    /// it returns an error.
    pub(crate) fn parse(&mut self) -> Result<Isni, ParseIsniError> {
        let mut digits = ArrayVec::new();

        // parse prefix
        if let Some(prefix) = self.parse_prefix()?
            && prefix == PREFIXES[0]
        {
            self.separator = Some(b' ');
        }

        // parses the first group of four ASCII digits
        digits
            .try_extend_from_slice(self.parse_ascii_digits(4)?)
            .expect("enough capacity");

        self.parse_separator()?;

        // parses the second group of four ASCII digits
        digits
            .try_extend_from_slice(self.parse_ascii_digits(4)?)
            .expect("enough capacity");

        self.parse_separator()?;

        // parses the third group of four ASCII digits
        digits
            .try_extend_from_slice(self.parse_ascii_digits(4)?)
            .expect("enough capacity");

        self.parse_separator()?;

        // parses the fourth group of three ASCII digits
        digits
            .try_extend_from_slice(self.parse_ascii_digits(3)?)
            .expect("enough capacity");

        // parse check character
        digits.push(self.parse_check_character()?);

        let isni = Isni { digits };
        isni.validate()?;

        // At this point, a complete, valid ISNI has been parsed, and it
        // is expected that the input contains no further bytes.
        if !self.is_done() {
            return Err(ParseIsniError {
                kind: ErrorKind::Length {
                    len: self.input.len() - self.position,
                },
            });
        }

        Ok(isni)
    }

    /// Parse prefixes
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn parse_prefix(
        &mut self,
    ) -> Result<Option<&'a [u8]>, ParseIsniError> {
        for needle in self.prefixes {
            if self.input.starts_with(needle) {
                self.position += needle.len();
                return Ok(Some(&self.input[..needle.len()]));
            }
        }

        Ok(None)
    }

    /// Parses the separator b'-'
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn parse_separator(&mut self) -> Result<(), ParseIsniError> {
        if let Some(separator) = self.separator {
            self.ensure_not_done()?;

            if separator != self.byte() {
                return Err(ParseIsniError {
                    kind: ErrorKind::Separator {
                        expected: separator,
                        actual: self.byte(),
                    },
                });
            }

            self.consume();
        }

        Ok(())
    }

    /// parses n consecutive ASCII digits
    fn parse_ascii_digits(
        &mut self,
        n: usize,
    ) -> Result<&[u8], ParseIsniError> {
        let start = self.position;
        let mut end = start;

        for _ in 0..n {
            self.ensure_not_done()?;
            let byte = self.byte();

            if !byte.is_ascii_digit() {
                return Err(ParseIsniError {
                    kind: ErrorKind::Digit {
                        value: byte,
                        position: self.position,
                    },
                });
            }

            self.consume();
            end += 1;
        }

        Ok(&self.input[start..end])
    }

    /// Parses the checksum
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn parse_check_character(&mut self) -> Result<u8, ParseIsniError> {
        self.ensure_not_done()?;
        let value = self.byte();
        self.consume();
        Ok(value)
    }

    /// Returns true if the end of input is reached
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn is_done(&self) -> bool {
        self.position == self.input.len()
    }

    /// Returns an error if the end of input is reached, otherwise the
    /// unit type.
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn ensure_not_done(&self) -> Result<(), ParseIsniError> {
        if self.is_done() {
            return Err(ParseIsniError {
                kind: ErrorKind::EndOfInput {
                    position: self.position,
                },
            });
        }

        Ok(())
    }

    /// Continue to the next byte
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn consume(&mut self) {
        self.position += 1;
    }

    /// Returns the current byte
    ///
    /// This function panics when a position beyond the end of the
    /// input is accessed.
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn byte(&self) -> u8 {
        self.input[self.position]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_isni_default() {
        macro_rules! parse_success {
            ($input:expr, $bytes:expr) => {
                assert_eq!(
                    Parser::new($input).parse().unwrap(),
                    Isni {
                        digits: ArrayVec::try_from(*$bytes).unwrap(),
                    }
                );
            };
        }

        parse_success!("0000000035414570", b"0000000035414570");
        parse_success!("0000000109229942", b"0000000109229942");
        parse_success!("0000000121442113", b"0000000121442113");
        parse_success!("0000000121214014", b"0000000121214014");
        parse_success!("0000000476699786", b"0000000476699786");
        parse_success!("0000000114756157", b"0000000114756157");
        parse_success!("0000000083504028", b"0000000083504028");
        parse_success!("0000000088400279", b"0000000088400279");
        parse_success!("000000012259352X", b"000000012259352X");
    }

    #[test]
    #[rustfmt::skip]
    fn test_parse_isni_with_prefixes() {
        macro_rules! parse_success {
            ($input:expr, $prefix:expr, $bytes:expr) => {
                assert_eq!(
                    Parser::new($input)
                        .with_prefixes(&[$prefix.as_bytes()])
                        .parse()
                        .unwrap(),
                    Isni {
                        digits: ArrayVec::try_from(*$bytes).unwrap(),
                    }
                );
            };
        }

        parse_success!("(isni)0000000035414570", "(isni)", b"0000000035414570");
        parse_success!("(isni)0000000109229942", "(isni)", b"0000000109229942");
        parse_success!("(isni)0000000121442113", "(isni)", b"0000000121442113");
        parse_success!("(isni)0000000121214014", "(isni)", b"0000000121214014");
        parse_success!("(isni)0000000476699786", "(isni)", b"0000000476699786");
        parse_success!("(isni)0000000114756157", "(isni)", b"0000000114756157");
        parse_success!("(isni)0000000083504028", "(isni)", b"0000000083504028");
        parse_success!("(isni)0000000088400279", "(isni)", b"0000000088400279");
        parse_success!("(isni)000000012259352X", "(isni)", b"000000012259352X");

        parse_success!("ISNI 0000 0000 3541 4570", "ISNI ", b"0000000035414570");
        parse_success!("ISNI 0000 0001 0922 9942", "ISNI ", b"0000000109229942");
        parse_success!("ISNI 0000 0001 2144 2113", "ISNI ", b"0000000121442113");
        parse_success!("ISNI 0000 0001 2121 4014", "ISNI ", b"0000000121214014");
        parse_success!("ISNI 0000 0004 7669 9786", "ISNI ", b"0000000476699786");
        parse_success!("ISNI 0000 0001 1475 6157", "ISNI ", b"0000000114756157");
        parse_success!("ISNI 0000 0000 8350 4028", "ISNI ", b"0000000083504028");
        parse_success!("ISNI 0000 0000 8840 0279", "ISNI ", b"0000000088400279");
        parse_success!("ISNI 0000 0001 2259 352X", "ISNI ", b"000000012259352X");
    }

    #[test]
    fn test_invalid_digit() {
        macro_rules! parse_error {
            ($input:expr, $value:expr, $position:expr) => {
                assert_eq!(
                    Parser::new($input).parse().unwrap_err(),
                    ParseIsniError {
                        kind: ErrorKind::Digit {
                            value: $value,
                            position: $position,
                        }
                    }
                );
            };
        }

        parse_error!("a000000122905087", b'a', 0);
        parse_error!("0a00000122905087", b'a', 1);
        parse_error!("00a0000122905087", b'a', 2);
        parse_error!("000a000122905087", b'a', 3);
        parse_error!("0000a00122905087", b'a', 4);
        parse_error!("00000a0122905087", b'a', 5);
        parse_error!("000000a122905087", b'a', 6);
        parse_error!("0000000a22905087", b'a', 7);
        parse_error!("00000001a2905087", b'a', 8);
        parse_error!("000000012a905087", b'a', 9);
        parse_error!("0000000122a05087", b'a', 10);
        parse_error!("00000001229a5087", b'a', 11);
        parse_error!("000000012290a087", b'a', 12);
        parse_error!("0000000122905a87", b'a', 13);
        parse_error!("00000001229050a7", b'a', 14);
    }

    #[test]
    fn test_invalid_separator() {
        macro_rules! parse_error {
            ($input:expr, $actual:expr) => {
                assert_eq!(
                    Parser::new($input)
                        .with_prefixes(&PREFIXES)
                        .parse()
                        .unwrap_err(),
                    ParseIsniError {
                        kind: ErrorKind::Separator {
                            expected: b' ',
                            actual: $actual,
                        }
                    }
                );
            };
        }

        parse_error!("ISNI 0000-0001-2290-5087", b'-');
        parse_error!("ISNI 0000 0001-2290-5087", b'-');
        parse_error!("ISNI 0000 0001 2290-5087", b'-');
    }

    #[test]
    fn test_invalid_check_digit() {
        macro_rules! parse_error {
            ($input:expr, $expected:expr, $actual:expr) => {
                assert_eq!(
                    Parser::new($input).parse().unwrap_err(),
                    ParseIsniError {
                        kind: ErrorKind::CheckDigit {
                            expected: $expected,
                            actual: $actual,
                        }
                    }
                );
            };
        }

        parse_error!("000000012290508_", b'7', b'_');
        parse_error!("0000000122905080", b'7', b'0');
        parse_error!("0000000122905081", b'7', b'1');
        parse_error!("0000000122905082", b'7', b'2');
        parse_error!("0000000122905083", b'7', b'3');
        parse_error!("0000000122905084", b'7', b'4');
        parse_error!("0000000122905085", b'7', b'5');
        parse_error!("0000000122905086", b'7', b'6');
        parse_error!("0000000122905088", b'7', b'8');
        parse_error!("0000000122905089", b'7', b'9');
        parse_error!("000000012290508X", b'7', b'X');
    }

    #[test]
    fn test_parse_end_of_input() {
        macro_rules! parse_error {
            ($input:expr, $position:expr) => {
                assert_eq!(
                    Parser::new($input).parse().unwrap_err(),
                    ParseIsniError {
                        kind: ErrorKind::EndOfInput {
                            position: $position,
                        }
                    }
                );
            };
        }

        parse_error!("", 0);
        parse_error!("0", 1);
        parse_error!("00", 2);
        parse_error!("000", 3);
        parse_error!("0000", 4);
        parse_error!("00000", 5);
        parse_error!("000000", 6);
        parse_error!("0000000", 7);
        parse_error!("00000001", 8);
        parse_error!("000000012", 9);
        parse_error!("0000000122", 10);
        parse_error!("00000001229", 11);
        parse_error!("000000012290", 12);
        parse_error!("0000000122905", 13);
        parse_error!("00000001229050", 14);
        parse_error!("000000012290508", 15);
    }

    #[test]
    fn test_parse_invalid_length() {
        macro_rules! parse_error {
            ($input:expr, $len:expr) => {
                assert_eq!(
                    Parser::new($input).parse().unwrap_err(),
                    ParseIsniError {
                        kind: ErrorKind::Length { len: $len }
                    }
                );
            };
        }

        parse_error!("0000000122905087_", 1);
        parse_error!("0000000122905087__", 2);
    }
}
