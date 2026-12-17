//! Zstandard (`*.zst`) compression.

use std::fmt::{self, Debug};
use std::io::{self, BufReader, Read, Write};
use std::num::NonZero;
use std::thread;

use ::zstd::stream::{read, write};
use ::zstd::{DEFAULT_COMPRESSION_LEVEL, compression_level_range};

use super::{Compression, invalid_level};

/// Creates a decoder, which decompresses data read from `source`.
pub(super) fn decoder<R: Read>(source: R) -> io::Result<Decoder<R>> {
    // Wraps `source` in a `BufReader` of the size zstd prefers
    // (`ZSTD_DStreamInSize`). Concatenated frames are decoded as one
    // stream.
    read::Decoder::new(source).map(Decoder)
}

/// Creates an encoder with the given compression `level`
/// (`-131072..=22`; `None` or `0` select the default level `3`), which
/// writes the compressed data into `sink`.
pub(super) fn encoder<W: Write>(
    sink: W,
    level: Option<i32>,
) -> io::Result<Encoder<W>> {
    let level = level.unwrap_or(DEFAULT_COMPRESSION_LEVEL);
    let supported = compression_level_range();
    if !supported.contains(&level) {
        return Err(invalid_level(Compression::Zstd, level, supported));
    }

    let mut encoder = write::Encoder::new(sink, level)?;

    // Like the `zstd` command line tool, store a checksum of the
    // content, so that corrupt files are detected on reading.
    encoder.include_checksum(true)?;

    // Compress in worker threads, one per available CPU. Even a single
    // worker overlaps compression with writing to the sink. The output
    // doesn't depend on the number of workers.
    let workers =
        thread::available_parallelism().map_or(1, NonZero::get);
    encoder.multithread(u32::try_from(workers).unwrap_or(u32::MAX))?;

    Ok(Encoder(encoder))
}

/// Decompresses a Zstandard stream read from `R`.
pub(super) struct Decoder<R: Read>(
    read::Decoder<'static, BufReader<R>>,
);

impl<R: Read> Read for Decoder<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        self.0.read_to_end(buf)
    }
}

impl<R: Read> Debug for Decoder<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Decoder").finish_non_exhaustive()
    }
}

/// Compresses everything written to it into a Zstandard frame.
///
/// The frame is only complete after [`Encoder::try_finish`] or
/// [`Encoder::finish`].
pub(super) struct Encoder<W: Write>(write::Encoder<'static, W>);

impl<W: Write> Encoder<W> {
    /// Ends the frame and flushes the sink. Calling it again after it
    /// succeeded only flushes the sink.
    pub(super) fn try_finish(&mut self) -> io::Result<()> {
        self.0.do_finish()?;
        self.0.get_mut().flush()
    }

    /// Ends the frame and returns the sink.
    pub(super) fn finish(mut self) -> io::Result<W> {
        self.try_finish()?;
        self.0.finish()
    }
}

impl<W: Write> Write for Encoder<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    /// Makes everything written so far decodable (ending the current
    /// block early) and flushes the sink.
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl<W: Write> Debug for Encoder<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Encoder").finish_non_exhaustive()
    }
}
