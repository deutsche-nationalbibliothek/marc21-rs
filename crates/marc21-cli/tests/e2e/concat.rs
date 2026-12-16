use std::fs;

use crate::prelude::*;

#[test]
fn concat_stdin() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("concat")
        .write_stdin(fs::read(data_dir().join("ada.mrc"))?)
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(fs::read(
            data_dir().join("ada.mrc"),
        )?))
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-"])
        .write_stdin(fs::read(data_dir().join("ada.mrc"))?)
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(fs::read(
            data_dir().join("ada.mrc"),
        )?))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn concat_stdout() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-s"])
        .arg(data_dir().join("invalid.mrc"))
        .arg(data_dir().join("ada.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(fs::read(
            data_dir().join("ada.mrc"),
        )?))
        .stderr(predicates::str::is_empty());

    Ok(())
}

compression_tests!(concat_output);

fn concat_output(compression: Compression) -> TestResult {
    let temp_dir = TempDir::new()?;
    let output = temp_dir.child(compressed("out.mrc", compression));

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-s"])
        .arg(data_file("ada.mrc", compression))
        .arg(data_dir().join("invalid.mrc"))
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let actual = read_decompressed(output.path())?;

    let ada = fs::read(data_dir().join("ada.mrc"))?;
    let mut expected = Vec::with_capacity(ada.len() * 2);
    expected.extend_from_slice(&ada);
    expected.extend_from_slice(&ada);

    assert_eq!(actual, expected);

    temp_dir.close()?;
    Ok(())
}

#[test]
fn concat_skip_invalid() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("concat")
        .arg(data_dir().join("invalid.mrc"))
        .assert();

    assert
        .failure()
        .code(1)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::starts_with(
            "error: could not parse record (line 1",
        ));

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-s"])
        .arg(data_dir().join("invalid.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn concat_where() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-s"])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .arg(data_dir().join("ada.mrc"))
        .args(["--where", "001 == '119232022'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(fs::read(
            data_dir().join("ada.mrc"),
        )?))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn concat_limit() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "--limit", "1"])
        .arg(data_dir().join("ada.mrc"))
        .arg(data_dir().join("ada.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(fs::read(
            data_dir().join("ada.mrc"),
        )?))
        .stderr(predicates::str::is_empty());

    let temp_dir = TempDir::new()?;
    let output = temp_dir.child("out.mrc");

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-s", "-l", "2"])
        .arg(data_dir().join("ada.mrc"))
        .arg(data_dir().join("invalid.mrc"))
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let actual = fs::read(output.path())?;

    let ada = fs::read(data_dir().join("ada.mrc"))?;
    let mut expected = Vec::with_capacity(ada.len() * 2);
    expected.extend_from_slice(&ada);
    expected.extend_from_slice(&ada);

    assert_eq!(actual, expected);

    temp_dir.close()?;
    Ok(())
}

#[test]
fn concat_append() -> TestResult {
    let temp_dir = TempDir::new()?;
    let output = temp_dir.child("out.mrc");

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-s"])
        .arg(data_dir().join("ada.mrc.gz"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "-s"])
        .arg(data_dir().join("ada.mrc"))
        .arg(data_dir().join("invalid.mrc"))
        .args(["--append", "-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let actual = fs::read(output.path())?;

    let ada = fs::read(data_dir().join("ada.mrc"))?;
    let mut expected = Vec::with_capacity(ada.len() * 2);
    expected.extend_from_slice(&ada);
    expected.extend_from_slice(&ada);

    assert_eq!(actual, expected);

    temp_dir.close()?;
    Ok(())
}

compression_tests!(concat_append_compressed: gzip, zstd);

fn concat_append_compressed(compression: Compression) -> TestResult {
    let temp_dir = TempDir::new()?;
    let output = temp_dir.child(compressed("out.mrc", compression));

    for _ in 0..2 {
        let mut cmd = marc21_cmd();
        let assert = cmd
            .args(["concat", "-s"])
            .arg(data_file("ada.mrc", compression))
            .args(["--append", "-o", output.to_str().unwrap()])
            .assert();

        assert
            .success()
            .code(0)
            .stdout(predicates::str::is_empty())
            .stderr(predicates::str::is_empty());
    }

    let ada = fs::read(data_dir().join("ada.mrc"))?;
    let actual = read_decompressed(output.path())?;
    assert_eq!(actual, [&ada[..], &ada[..]].concat());

    let mut cmd = marc21_cmd();
    let assert = cmd.args(["count"]).arg(output.path()).assert();
    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("2\n"))
        .stderr(predicates::str::is_empty());

    temp_dir.close()?;
    Ok(())
}

#[test]
fn concat_compression_levels() -> TestResult {
    let temp_dir = TempDir::new()?;
    let expected = fs::read(data_dir().join("ada.mrc"))?;

    let cases = [
        (Compression::Gzip, "0"),
        (Compression::Gzip, "9"),
        (Compression::Zstd, "-131072"),
        (Compression::Zstd, "-5"),
        (Compression::Zstd, "0"),
        (Compression::Zstd, "19"),
    ];

    for (compression, level) in cases {
        let output = temp_dir.child(compressed("out.mrc", compression));

        let mut cmd = marc21_cmd();
        let assert = cmd
            .args(["concat", "--compression", level])
            .arg(data_dir().join("ada.mrc"))
            .args(["-o", output.to_str().unwrap()])
            .assert();

        assert
            .success()
            .code(0)
            .stdout(predicates::str::is_empty())
            .stderr(predicates::str::is_empty());

        let actual = read_decompressed(output.path())?;
        assert_eq!(actual, expected, "{compression}, level {level}");
    }

    temp_dir.close()?;
    Ok(())
}

#[test]
fn concat_invalid_compression_level() -> TestResult {
    let temp_dir = TempDir::new()?;

    // A valid Zstandard level, but not a valid Gzip level.
    let output = temp_dir.child("out.mrc.gz");
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "--compression", "10"])
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .failure()
        .code(1)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::starts_with(
            "error: invalid Gzip compression level 10 (supported \
             levels: 0..=9)",
        ));

    // Out of range for every compression format.
    let output = temp_dir.child("out.mrc.zst");
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["concat", "--compression", "23"])
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .failure()
        .code(2)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::contains("23 is not in -131072..=22"));

    temp_dir.close()?;
    Ok(())
}

#[test]
fn concat_tee() -> TestResult {
    let mut cmd = marc21_cmd();
    let temp_dir = TempDir::new()?;
    let output = temp_dir.child("tee.mrc");

    let assert = cmd
        .args(["concat", "-s"])
        .args(["--tee", output.to_str().unwrap()])
        .arg(data_dir().join("invalid.mrc"))
        .arg(data_dir().join("ada.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(fs::read(
            data_dir().join("ada.mrc"),
        )?))
        .stderr(predicates::str::is_empty());

    let actual = fs::read(output.path())?;

    let ada = fs::read(data_dir().join("ada.mrc"))?;
    let mut expected = Vec::with_capacity(ada.len());
    expected.extend_from_slice(&ada);

    assert_eq!(actual, expected);

    temp_dir.close()?;
    Ok(())
}
