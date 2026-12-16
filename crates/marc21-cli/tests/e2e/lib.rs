/// Runs a test function `fn $name(compression: Compression) ->
/// TestResult` once per compression format, as the tests
/// `$name::{none, gzip, zstd}`.
///
/// A subset of the formats can be selected explicitly, for example
/// `compression_tests!(concat_append_compressed: gzip, zstd)`.
macro_rules! compression_tests {
    ($($name:ident),+ $(,)?) => {
        $(compression_tests!($name: none, gzip, zstd);)+
    };
    ($name:ident: $($format:ident),+ $(,)?) => {
        mod $name {
            $(compression_tests!(@test $name $format);)+
        }
    };
    (@test $name:ident none) => {
        compression_tests!(@test $name none None);
    };
    (@test $name:ident gzip) => {
        compression_tests!(@test $name gzip Gzip);
    };
    (@test $name:ident zstd) => {
        compression_tests!(@test $name zstd Zstd);
    };
    (@test $name:ident $format:ident $variant:ident) => {
        #[test]
        fn $format() -> $crate::prelude::TestResult {
            super::$name($crate::prelude::Compression::$variant)
        }
    };
}

#[cfg(feature = "build")]
mod build_completion;
#[cfg(feature = "build")]
mod build_man;
mod concat;
mod count;
mod dedup;
mod describe;
mod filter;
mod frequency;
mod glimpse;
mod grep;
mod hash;
mod invalid;
mod partition;
mod print;
mod sample;
mod select;
mod skosify;
mod split;

pub(crate) mod prelude {
    use std::env::current_dir;
    use std::fs::File;
    use std::io::{self, Read};
    use std::path::{Path, PathBuf};
    use std::sync::LazyLock;

    use assert_cmd::Command;
    pub(crate) use assert_fs::TempDir;
    pub(crate) use assert_fs::prelude::*;
    pub(crate) use marc21::io::Compression;
    use marc21::io::Decoder;
    pub(crate) use predicates::prelude::PredicateBooleanExt;

    // `compression_tests!` must cover every compression format.
    const _: () = assert!(Compression::ALL.len() == 3);

    pub(crate) type TestResult = anyhow::Result<()>;

    #[inline(always)]
    pub(crate) fn marc21_cmd() -> Command {
        Command::new(assert_cmd::cargo::cargo_bin!("marc21"))
    }

    pub(crate) fn data_dir() -> &'static PathBuf {
        static DATA_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
            current_dir()
                .unwrap()
                .join("../marc21/tests/data")
                .canonicalize()
                .unwrap()
                .to_path_buf()
        });

        &DATA_DIR
    }

    /// Returns `path` with the file extension of `compression`
    /// appended, e.g. `ada.mrc` becomes `ada.mrc.gz`.
    pub(crate) fn compressed<P: AsRef<Path>>(
        path: P,
        compression: Compression,
    ) -> PathBuf {
        let mut path = path.as_ref().as_os_str().to_owned();
        if let Some(ext) = compression.extension() {
            path.push(".");
            path.push(ext);
        }

        path.into()
    }

    /// Returns the path of the test data file `name`, compressed with
    /// `compression`.
    pub(crate) fn data_file(
        name: &str,
        compression: Compression,
    ) -> PathBuf {
        compressed(data_dir().join(name), compression)
    }

    /// Reads the whole file at `path`, decompressed according to its
    /// file extension. A compressed file must also be decompressed to
    /// the same data by the reference tool (`gzip` or `zstd`), if it's
    /// installed.
    pub(crate) fn read_decompressed<P: AsRef<Path>>(
        path: P,
    ) -> io::Result<Vec<u8>> {
        let path = path.as_ref();
        let compression = Compression::from_path(path);
        let mut data = Vec::new();
        Decoder::new(File::open(path)?, compression)?
            .read_to_end(&mut data)?;

        let reference = decompress_with_tool(path, compression)?;
        if let Some(expected) = reference {
            assert!(
                data == expected,
                "{}: differs from reference tool output",
                path.display()
            );
        }

        Ok(data)
    }

    /// Decompresses the file at `path` with the reference tool of
    /// `compression`. Returns `None` without compression or if the tool
    /// isn't installed.
    fn decompress_with_tool(
        path: &Path,
        compression: Compression,
    ) -> io::Result<Option<Vec<u8>>> {
        let program = match compression {
            Compression::Gzip => "gzip",
            Compression::Zstd => "zstd",
            _ => return Ok(None),
        };

        let output = match std::process::Command::new(program)
            .args(["-d", "-c"])
            .arg(path)
            .output()
        {
            Ok(output) => output,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                eprintln!("`{program}` not found, skipping check");
                return Ok(None);
            }
            Err(e) => return Err(e),
        };

        assert!(
            output.status.success(),
            "`{program} -dc {}` failed ({}): {}",
            path.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim_end()
        );

        Ok(Some(output.stdout))
    }

    /// Like [`read_decompressed`], but returns a string (without
    /// carriage returns on Windows).
    pub(crate) fn read_decompressed_to_string<P: AsRef<Path>>(
        path: P,
    ) -> anyhow::Result<String> {
        let mut data = String::from_utf8(read_decompressed(path)?)?;
        if cfg!(windows) {
            data = data.replace('\r', "");
        }

        Ok(data)
    }
}
