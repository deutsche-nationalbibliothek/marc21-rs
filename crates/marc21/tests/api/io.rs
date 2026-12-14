use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::PathBuf;

use marc21::io::{Compression, Decoder, Encoder};
use marc21::prelude::*;

use crate::prelude::*;

/// Test data files that exist uncompressed and in every compression
/// format.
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

#[test]
fn compression_from_path() {
    assert_eq!(Compression::from_path("a.mrc"), Compression::None);
    assert_eq!(Compression::from_path("a.mrc.gz"), Compression::Gzip);
    assert_eq!(Compression::from_path("dir.gz/a"), Compression::None);
    assert_eq!(Compression::from_path("gz"), Compression::None);
    assert_eq!(Compression::from_path("-"), Compression::None);
}

#[test]
fn decoder_reads_all_formats() -> TestResult {
    for name in FILES {
        let expected = fs::read(data_file(name, Compression::None))?;

        for &compression in Compression::ALL {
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
fn reader_from_path_decompresses() -> TestResult {
    for &compression in Compression::ALL {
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
fn decoder_rejects_truncated_input() -> TestResult {
    for &compression in Compression::ALL {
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
fn encoder_round_trip() -> TestResult {
    let data = fs::read(data_file("DUMP.mrc", Compression::None))?;

    for &compression in Compression::ALL {
        for level in [None, Some(0), Some(1), Some(9)] {
            let encoded = encode(&data, compression, level)?;
            let decoded = decode(&encoded, compression)?;
            assert_eq!(data, decoded, "{compression}, level {level:?}");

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

    for &compression in Compression::ALL {
        let mut encoder = Encoder::new(Vec::new(), compression, None)?;
        for (i, chunk) in data.chunks(7).enumerate() {
            encoder.write_all(chunk)?;
            if i % 50 == 0 {
                encoder.flush()?;
            }
        }

        let decoded = decode(&encoder.finish()?, compression)?;
        assert_eq!(data, decoded, "{compression}");
    }

    Ok(())
}

#[test]
fn encoder_finishes_on_drop() -> TestResult {
    let data = fs::read(data_file("ada.mrc", Compression::None))?;

    for &compression in Compression::ALL {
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
    }

    Ok(())
}

#[test]
fn encoder_rejects_invalid_levels() {
    for level in [-1, 10] {
        let error =
            Encoder::new(Vec::new(), Compression::Gzip, Some(level))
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
