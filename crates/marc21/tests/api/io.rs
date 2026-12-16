use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;

use marc21::io::{Compression, Decoder, Encoder};
use marc21::prelude::*;

use crate::prelude::*;

/// Test data files that exist uncompressed and in every compression
/// format. The compressed files were written by the respective
/// reference tool (`gzip`, `zstd`), so these tests check the decoders
/// against them.
const FILES: [&str; 8] = [
    "ada.mrc",
    "ada.mrk",
    "ALLOW0.csv",
    "ALLOW0.txt",
    "ALLOW1.csv",
    "ALLOW1.txt",
    "DUMP.mrc",
    "kla.mrc",
];

/// The compression formats enabled by the crate features.
#[cfg(feature = "zstd")]
const ENABLED: &[Compression] = Compression::ALL;
#[cfg(not(feature = "zstd"))]
const ENABLED: &[Compression] = &[Compression::None, Compression::Gzip];

fn data_file(name: &str, compression: Compression) -> PathBuf {
    let mut path = format!("tests/data/{name}");
    if let Some(ext) = compression.extension() {
        path = format!("{path}.{ext}");
    }

    path.into()
}

fn decode(
    data: &[u8],
    compression: Compression,
) -> io::Result<Vec<u8>> {
    let mut decoded = Vec::new();
    Decoder::new(data, compression)?.read_to_end(&mut decoded)?;
    Ok(decoded)
}

fn encode(
    data: &[u8],
    compression: Compression,
    level: Option<i32>,
) -> io::Result<Vec<u8>> {
    let mut encoder = Encoder::new(Vec::new(), compression, level)?;
    encoder.write_all(data)?;
    encoder.finish()
}

/// Checks that the reference tool of `compression` (`gzip` or `zstd`)
/// decompresses `data` to `expected`. Nothing is checked without
/// compression or if the tool isn't installed.
fn check_with_tool(
    data: &[u8],
    expected: &[u8],
    compression: Compression,
) -> TestResult {
    let program = match compression {
        Compression::Gzip => "gzip",
        Compression::Zstd => "zstd",
        _ => return Ok(()),
    };

    let mut child = match Command::new(program)
        .args(["-d", "-c"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            eprintln!("`{program}` not found, skipping check");
            return Ok(());
        }
        Err(e) => return Err(e.into()),
    };

    // Feed the input from another thread, so that neither side blocks
    // on a full pipe.
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let (written, output) = thread::scope(|s| {
        let writer = s.spawn(move || stdin.write_all(data));
        let output = child.wait_with_output();
        (writer.join().expect("writer thread panicked"), output)
    });

    let output = output?;
    assert!(
        output.status.success(),
        "`{program} -dc` failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim_end()
    );
    written?;

    assert!(output.stdout == expected, "`{program} -dc`: wrong data");
    Ok(())
}

#[test]
fn compression_from_path() {
    assert_eq!(Compression::from_path("a.mrc"), Compression::None);
    assert_eq!(Compression::from_path("a.mrc.gz"), Compression::Gzip);
    assert_eq!(Compression::from_path("a.mrc.zst"), Compression::Zstd);
    assert_eq!(Compression::from_path("dir.gz/a"), Compression::None);
    assert_eq!(Compression::from_path("dir.zst/a"), Compression::None);
    assert_eq!(Compression::from_path("gz"), Compression::None);
    assert_eq!(Compression::from_path("zst"), Compression::None);
    assert_eq!(Compression::from_path("-"), Compression::None);
}

#[test]
fn decoder_reads_all_formats() -> TestResult {
    for name in FILES {
        let expected = fs::read(data_file(name, Compression::None))?;

        for &compression in ENABLED {
            let path = data_file(name, compression);
            let mut actual = Vec::new();
            Decoder::new(
                File::open(&path)?,
                Compression::from_path(&path),
            )?
            .read_to_end(&mut actual)?;

            assert_eq!(expected, actual, "{}", path.display());
        }
    }

    Ok(())
}

#[test]
fn reference_tools_read_test_data() -> TestResult {
    for name in FILES {
        let expected = fs::read(data_file(name, Compression::None))?;

        for &compression in ENABLED {
            let data = fs::read(data_file(name, compression))?;
            check_with_tool(&data, &expected, compression)?;
        }
    }

    Ok(())
}

#[test]
fn reader_from_path_decompresses() -> TestResult {
    for &compression in ENABLED {
        let mut reader =
            MarcReadOptions::default().try_into_reader_from_path(
                data_file("ada.mrc", compression),
            )?;

        let mut count = 0;
        while let Some(result) = reader.next_byte_record() {
            let record = result.expect("valid record");
            assert_eq!(record.raw_data(), Some(ADA_LOVELACE));
            count += 1;
        }

        assert_eq!(count, 1, "{compression}");
    }

    Ok(())
}

#[test]
fn decoder_reads_concatenated_streams() -> TestResult {
    let mut expected =
        fs::read(data_file("ada.mrc", Compression::None))?;
    expected.extend(fs::read(data_file("kla.mrc", Compression::None))?);

    for &compression in ENABLED {
        let ada = fs::read(data_file("ada.mrc", compression))?;
        let kla = fs::read(data_file("kla.mrc", compression))?;

        assert_eq!(
            decode(&[ada, kla].concat(), compression)?,
            expected,
            "{compression}"
        );
    }

    Ok(())
}

#[test]
fn decoder_rejects_truncated_input() -> TestResult {
    for &compression in ENABLED {
        if compression == Compression::None {
            continue;
        }

        let data = fs::read(data_file("DUMP.mrc", compression))?;
        let result = decode(&data[..data.len() / 2], compression);
        assert!(result.is_err(), "{compression}");
    }

    Ok(())
}

#[test]
#[cfg(feature = "zstd")]
fn zstd_decoder_rejects_corrupt_input() -> TestResult {
    let mut data = fs::read(data_file("DUMP.mrc", Compression::Zstd))?;
    let middle = data.len() / 2;
    data[middle..middle + 8].fill(0);

    assert!(decode(&data, Compression::Zstd).is_err());
    Ok(())
}

#[test]
fn encoder_round_trip() -> TestResult {
    let data = fs::read(data_file("DUMP.mrc", Compression::None))?;

    for &compression in ENABLED {
        let levels: &[i32] = match compression {
            Compression::Zstd => &[-131072, -5, 0, 1, 19],
            _ => &[0, 1, 9],
        };

        let levels = levels.iter().copied().map(Some);
        for level in [None].into_iter().chain(levels) {
            let encoded = encode(&data, compression, level)?;
            let decoded = decode(&encoded, compression)?;
            assert_eq!(data, decoded, "{compression}, level {level:?}");
            check_with_tool(&encoded, &data, compression)?;

            if compression == Compression::None {
                assert_eq!(data, encoded);
            } else if level.is_none_or(|level| level > 0) {
                assert!(
                    encoded.len() < data.len() / 2,
                    "{compression}, level {level:?}"
                );
            }
        }
    }

    Ok(())
}

#[test]
fn encoder_small_writes_and_flushes() -> TestResult {
    let data = fs::read(data_file("ada.mrc", Compression::None))?;

    for &compression in ENABLED {
        let mut encoder = Encoder::new(Vec::new(), compression, None)?;
        for (i, chunk) in data.chunks(7).enumerate() {
            encoder.write_all(chunk)?;
            if i % 50 == 0 {
                encoder.flush()?;
            }
        }

        let encoded = encoder.finish()?;
        let decoded = decode(&encoded, compression)?;
        assert_eq!(data, decoded, "{compression}");
        check_with_tool(&encoded, &data, compression)?;
    }

    Ok(())
}

#[test]
fn encoder_finishes_on_drop() -> TestResult {
    let data = fs::read(data_file("ada.mrc", Compression::None))?;

    for &compression in ENABLED {
        let mut encoded = Vec::new();
        {
            let mut encoder =
                Encoder::new(&mut encoded, compression, None)?;
            encoder.write_all(&data)?;
        }

        assert_eq!(
            data,
            decode(&encoded, compression)?,
            "{compression}"
        );
        check_with_tool(&encoded, &data, compression)?;
    }

    Ok(())
}

#[test]
fn encoder_streams_can_be_concatenated() -> TestResult {
    let ada = fs::read(data_file("ada.mrc", Compression::None))?;
    let kla = fs::read(data_file("kla.mrc", Compression::None))?;
    let expected = [&ada[..], &kla[..]].concat();

    for &compression in ENABLED {
        let encoded = [
            encode(&ada, compression, None)?,
            encode(&kla, compression, None)?,
        ]
        .concat();

        assert_eq!(
            decode(&encoded, compression)?,
            expected,
            "{compression}"
        );
        check_with_tool(&encoded, &expected, compression)?;
    }

    Ok(())
}

#[test]
fn encoder_rejects_invalid_levels() {
    let invalid = [(Compression::Gzip, -1), (Compression::Gzip, 10)];
    #[cfg(feature = "zstd")]
    let invalid = invalid
        .into_iter()
        .chain([(Compression::Zstd, -131073), (Compression::Zstd, 23)]);

    for (compression, level) in invalid {
        let error = Encoder::new(Vec::new(), compression, Some(level))
            .expect_err("invalid level");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    assert_eq!(
        Encoder::new(Vec::new(), Compression::Gzip, Some(10))
            .expect_err("invalid level")
            .to_string(),
        "invalid Gzip compression level 10 (supported levels: 0..=9)"
    );
    assert!(
        Encoder::new(Vec::new(), Compression::None, Some(99)).is_ok()
    );
}

#[test]
#[cfg(not(feature = "zstd"))]
fn zstd_is_unsupported_without_feature() {
    let error =
        Decoder::new(&b""[..], Compression::Zstd).expect_err("no zstd");
    assert_eq!(error.kind(), io::ErrorKind::Unsupported);

    let error = Encoder::new(Vec::new(), Compression::Zstd, None)
        .expect_err("no zstd");
    assert_eq!(error.kind(), io::ErrorKind::Unsupported);
}
