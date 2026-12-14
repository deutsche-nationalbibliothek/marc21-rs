use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Cursor, StdoutLock, Write, stdout};
use std::path::{Path, PathBuf};

use marc21::ByteRecord;
use marc21::io::{Compression, Encoder};
use sha2::{Digest, Sha256};

use crate::error::CliError;

pub(crate) fn sha256(record: &ByteRecord) -> io::Result<Vec<u8>> {
    let mut hasher = Sha256::new();

    if let Some(data) = record.raw_data() {
        hasher.update(data);
    } else {
        let mut out = Cursor::new(Vec::<u8>::new());
        record.write_to(&mut out)?;

        let data = out.into_inner();
        hasher.update(data);
    }

    Ok(hasher.finalize().to_vec())
}

/// Returns `true` if the file name of `path` has the extension `ext`,
/// ignoring a trailing compression extension like `.gz` or `.zst`.
///
/// For example, `out.tsv`, `out.tsv.gz` and `out.tsv.zst` all have the
/// extension `tsv`.
pub(crate) fn has_extension<P: AsRef<Path>>(
    path: P,
    ext: &str,
) -> bool {
    let mut path = path.as_ref();
    if Compression::from_path(path) != Compression::None {
        path = Path::new(path.file_stem().unwrap_or_default());
    }

    path.extension().is_some_and(|e| e == ext)
}

#[derive(Default)]
pub(crate) struct WriterBuilder {
    level: Option<i32>,
    append: bool,
}

impl WriterBuilder {
    pub fn with_compression(mut self, level: i32) -> Self {
        self.level = Some(level);
        self
    }

    pub fn append(mut self, yes: bool) -> Self {
        self.append = yes;
        self
    }

    /// Creates a writer to `path`, or to `stdout` if there is no path.
    /// The output is compressed according to the file extension of the
    /// path (see [`Compression::from_path`]).
    pub fn try_from_path_or_stdout(
        self,
        path: Option<PathBuf>,
    ) -> Result<Writer, CliError> {
        let Some(path) = path else {
            return Ok(Writer::Stdout(BufWriter::new(stdout().lock())));
        };

        let compression = Compression::from_path(&path);
        if self.append && compression != Compression::None {
            return Err(CliError::AdHoc(format!(
                "Appending to {compression} compressed output is not supported."
            )));
        }

        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(!self.append)
            .append(self.append)
            .open(path)?;

        let encoder = Encoder::new(file, compression, self.level)?;
        Ok(Writer::File(BufWriter::new(encoder)))
    }
}

pub(crate) enum Writer {
    Stdout(BufWriter<StdoutLock<'static>>),
    File(BufWriter<Encoder<File>>),
}

impl Writer {
    /// Flushes all buffered data and, for compressed output, writes the
    /// end of the compressed stream.
    pub fn finish(self) -> io::Result<()> {
        match self {
            Self::Stdout(mut wtr) => wtr.flush(),
            Self::File(wtr) => {
                wtr.into_inner()
                    .map_err(|e| e.into_error())?
                    .finish()?;
                Ok(())
            }
        }
    }
}

impl Write for Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Stdout(wtr) => wtr.write(buf),
            Self::File(wtr) => wtr.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Stdout(wtr) => wtr.flush(),
            Self::File(wtr) => wtr.flush(),
        }
    }
}
