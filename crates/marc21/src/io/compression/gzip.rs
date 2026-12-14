//! Gzip (`*.gz`) compression.

use std::io::{self, Read, Write};

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use super::{Compression, invalid_level};

/// Decompresses a Gzip stream read from `R`.
pub(super) type Decoder<R> = GzDecoder<R>;

/// Compresses everything written to it into a Gzip stream.
pub(super) type Encoder<W> = GzEncoder<W>;

/// Creates a decoder, which decompresses data read from `source`.
pub(super) fn decoder<R: Read>(source: R) -> io::Result<Decoder<R>> {
    Ok(GzDecoder::new(source))
}

/// Creates an encoder with the given compression `level` (`0..=9`;
/// `None` selects the default level `6`), which writes the compressed
/// data into `sink`.
pub(super) fn encoder<W: Write>(
    sink: W,
    level: Option<i32>,
) -> io::Result<Encoder<W>> {
    let level = match level {
        None => flate2::Compression::default(),
        Some(level @ 0..=9) => {
            flate2::Compression::new(level.unsigned_abs())
        }
        Some(level) => {
            return Err(invalid_level(Compression::Gzip, level, 0..=9));
        }
    };

    Ok(GzEncoder::new(sink, level))
}
