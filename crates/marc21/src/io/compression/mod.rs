//! Transparent (de-)compression of input and output streams.

use std::fmt::{self, Display};
use std::io::{self, Read, Write};
use std::ops::RangeInclusive;
use std::path::Path;

mod gzip;
#[cfg(feature = "zstd")]
mod zstd;

/// A compression format, usually derived from a file extension.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Compression {
    /// No compression.
    #[default]
    None,
    /// Gzip (`*.gz`).
    Gzip,
    /// Zstandard (`*.zst`). Reading and writing it requires the `zstd`
    /// feature (enabled by default).
    Zstd,
}

impl Compression {
    /// All supported compression formats, including [`Self::None`].
    pub const ALL: &[Self] = &[Self::None, Self::Gzip, Self::Zstd];

    /// Determines the compression format from the extension of `path`.
    ///
    /// # Example
    ///
    /// ```rust
    /// use marc21::io::Compression;
    ///
    /// assert_eq!(Compression::from_path("ada.mrc"), Compression::None);
    /// assert_eq!(Compression::from_path("ada.mrc.gz"), Compression::Gzip);
    /// assert_eq!(
    ///     Compression::from_path("ada.mrc.zst"),
    ///     Compression::Zstd
    /// );
    /// ```
    pub fn from_path<P: AsRef<Path>>(path: P) -> Self {
        let extension = path.as_ref().extension().unwrap_or_default();

        Self::ALL
            .iter()
            .copied()
            .find(|c| c.extension().is_some_and(|ext| ext == extension))
            .unwrap_or_default()
    }

    /// Returns the file extension (without a leading dot) of the
    /// compression format, or `None` if there is no compression.
    ///
    /// # Example
    ///
    /// ```rust
    /// use marc21::io::Compression;
    ///
    /// assert_eq!(Compression::None.extension(), None);
    /// assert_eq!(Compression::Gzip.extension(), Some("gz"));
    /// assert_eq!(Compression::Zstd.extension(), Some("zst"));
    /// ```
    pub fn extension(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Gzip => Some("gz"),
            Self::Zstd => Some("zst"),
        }
    }
}

impl Display for Compression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "uncompressed",
            Self::Gzip => "Gzip",
            Self::Zstd => "Zstandard",
        })
    }
}

/// A reader that decompresses data read from `R`.
///
/// Concatenated streams, i.e. several Gzip members or Zstandard frames
/// in a row, are decoded as one.
///
/// # Example
///
/// ```rust
/// use std::fs::File;
/// use std::io::Read;
///
/// use marc21::io::{Compression, Decoder};
///
/// let path = "tests/data/ada.mrc.gz";
/// let mut decoder =
///     Decoder::new(File::open(path)?, Compression::from_path(path))?;
///
/// let mut data = Vec::new();
/// decoder.read_to_end(&mut data)?;
/// assert_eq!(data, std::fs::read("tests/data/ada.mrc")?);
///
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct Decoder<R: Read>(DecoderKind<R>);

#[derive(Debug)]
enum DecoderKind<R: Read> {
    None(R),
    Gzip(Box<gzip::Decoder<R>>),
    #[cfg(feature = "zstd")]
    Zstd(Box<zstd::Decoder<R>>),
}

impl<R: Read> Decoder<R> {
    /// Creates a new decoder, which decompresses data read from `inner`
    /// in the given compression format.
    ///
    /// # Errors
    ///
    /// Fails with [`io::ErrorKind::Unsupported`] if the compression
    /// format isn't enabled (see [`Compression::Zstd`]).
    pub fn new(inner: R, compression: Compression) -> io::Result<Self> {
        Ok(Self(match compression {
            Compression::None => DecoderKind::None(inner),
            Compression::Gzip => {
                DecoderKind::Gzip(Box::new(gzip::decoder(inner)?))
            }
            #[cfg(feature = "zstd")]
            Compression::Zstd => {
                DecoderKind::Zstd(Box::new(zstd::decoder(inner)?))
            }
            #[cfg(not(feature = "zstd"))]
            Compression::Zstd => return Err(zstd_disabled()),
        }))
    }
}

impl<R: Read> Read for Decoder<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match &mut self.0 {
            DecoderKind::None(rdr) => rdr.read(buf),
            DecoderKind::Gzip(rdr) => rdr.read(buf),
            #[cfg(feature = "zstd")]
            DecoderKind::Zstd(rdr) => rdr.read(buf),
        }
    }
}

/// A writer that compresses everything written to it into `W`.
///
/// The compressed stream is only complete after [`Encoder::finish`]
/// (or [`Encoder::try_finish`]) has been called. As a fallback, a
/// dropped encoder finishes the stream as well, but errors are
/// ignored then.
///
/// # Example
///
/// ```rust
/// use std::io::{Read, Write};
///
/// use marc21::io::{Compression, Decoder, Encoder};
///
/// let mut encoder =
///     Encoder::new(Vec::new(), Compression::Gzip, None)?;
/// encoder.write_all(b"Ada Lovelace")?;
/// let compressed = encoder.finish()?;
///
/// let mut decoder = Decoder::new(&compressed[..], Compression::Gzip)?;
/// let mut data = String::new();
/// decoder.read_to_string(&mut data)?;
/// assert_eq!(data, "Ada Lovelace");
///
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct Encoder<W: Write>(Option<EncoderKind<W>>);

#[derive(Debug)]
enum EncoderKind<W: Write> {
    None(W),
    Gzip(Box<gzip::Encoder<W>>),
    #[cfg(feature = "zstd")]
    Zstd(Box<zstd::Encoder<W>>),
}

impl<W: Write> Encoder<W> {
    /// Creates a new encoder, which compresses everything written to it
    /// in the given compression format into `inner`.
    ///
    /// The meaning of the compression `level` depends on the format:
    /// Gzip supports the levels `0..=9` (default `6`), Zstandard
    /// supports `-131072..=22` (default `3`, also selected by `0`),
    /// with negative levels trading compression ratio for speed. If
    /// `level` is `None`, the default level of the format is used. The
    /// level is ignored if there is no compression.
    ///
    /// Zstandard compression runs in background worker threads, one per
    /// available CPU, while the data is written.
    ///
    /// # Errors
    ///
    /// Fails with [`io::ErrorKind::InvalidInput`] if the level isn't
    /// supported by the format, or with [`io::ErrorKind::Unsupported`]
    /// if the compression format isn't enabled (see
    /// [`Compression::Zstd`]).
    pub fn new(
        inner: W,
        compression: Compression,
        level: Option<i32>,
    ) -> io::Result<Self> {
        let kind = match compression {
            Compression::None => EncoderKind::None(inner),
            Compression::Gzip => EncoderKind::Gzip(Box::new(
                gzip::encoder(inner, level)?,
            )),
            #[cfg(feature = "zstd")]
            Compression::Zstd => EncoderKind::Zstd(Box::new(
                zstd::encoder(inner, level)?,
            )),
            #[cfg(not(feature = "zstd"))]
            Compression::Zstd => return Err(zstd_disabled()),
        };

        Ok(Self(Some(kind)))
    }

    /// Writes the end of the compressed stream and flushes the inner
    /// writer. Calling it more than once has no further effect.
    pub fn try_finish(&mut self) -> io::Result<()> {
        match self.kind() {
            EncoderKind::None(wtr) => wtr.flush(),
            EncoderKind::Gzip(wtr) => wtr.try_finish(),
            #[cfg(feature = "zstd")]
            EncoderKind::Zstd(wtr) => wtr.try_finish(),
        }
    }

    /// Writes the end of the compressed stream, flushes and returns
    /// the inner writer.
    pub fn finish(mut self) -> io::Result<W> {
        self.try_finish()?;

        // `try_finish` succeeded, so taking the inner writer can't
        // lose any data.
        match self.0.take().expect("encoder is not finished yet") {
            EncoderKind::None(wtr) => Ok(wtr),
            EncoderKind::Gzip(wtr) => (*wtr).finish(),
            #[cfg(feature = "zstd")]
            EncoderKind::Zstd(wtr) => (*wtr).finish(),
        }
    }

    fn kind(&mut self) -> &mut EncoderKind<W> {
        self.0.as_mut().expect("encoder is not finished yet")
    }
}

impl<W: Write> Write for Encoder<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self.kind() {
            EncoderKind::None(wtr) => wtr.write(buf),
            EncoderKind::Gzip(wtr) => wtr.write(buf),
            #[cfg(feature = "zstd")]
            EncoderKind::Zstd(wtr) => wtr.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.kind() {
            EncoderKind::None(wtr) => wtr.flush(),
            EncoderKind::Gzip(wtr) => wtr.flush(),
            #[cfg(feature = "zstd")]
            EncoderKind::Zstd(wtr) => wtr.flush(),
        }
    }
}

impl<W: Write> Drop for Encoder<W> {
    fn drop(&mut self) {
        if self.0.is_some() {
            let _ = self.try_finish();
        }
    }
}

/// Returns the error for an unsupported compression `level`.
fn invalid_level(
    compression: Compression,
    level: i32,
    supported: RangeInclusive<i32>,
) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!(
            "invalid {compression} compression level {level} \
             (supported levels: {}..={})",
            supported.start(),
            supported.end()
        ),
    )
}

/// Returns the error for Zstandard (de-)compression without the `zstd`
/// feature.
#[cfg(not(feature = "zstd"))]
fn zstd_disabled() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "Zstandard compression is not supported (the `zstd` feature of \
         marc21 is disabled)",
    )
}
