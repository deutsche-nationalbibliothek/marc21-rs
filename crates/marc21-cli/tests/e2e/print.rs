use std::fs::read_to_string;

use assert_fs::TempDir;
use assert_fs::prelude::PathChild;
use predicates::prelude::PredicateBooleanExt;

use crate::prelude::*;

#[test]
fn print_stdout() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert =
        cmd.arg("print").arg(data_dir().join("ada.mrc")).assert();

    let mut output = read_to_string(data_dir().join("ada.txt"))?;
    if cfg!(windows) {
        output = output.replace('\r', "");
    }

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(output))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn print_output_text() -> TestResult {
    let mut cmd = marc21_cmd();
    let temp_dir = TempDir::new().unwrap();
    let output = temp_dir.child("out.txt");

    let assert = cmd
        .arg("print")
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let mut actual = read_to_string(output.path())?;
    if cfg!(windows) {
        actual = actual.replace('\r', "");
    }

    let mut expected = read_to_string(data_dir().join("ada.txt"))?;
    if cfg!(windows) {
        expected = expected.replace('\r', "");
    }

    assert_eq!(expected, actual);
    temp_dir.close()?;
    Ok(())
}

compression_tests!(print_output);

fn print_output(compression: Compression) -> TestResult {
    let temp_dir = TempDir::new()?;
    let output = temp_dir.child(compressed("out.txt", compression));

    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("print")
        .arg(data_file("ada.mrc", compression))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let actual = read_decompressed_to_string(output.path())?;
    let mut expected = read_to_string(data_dir().join("ada.txt"))?;
    if cfg!(windows) {
        expected = expected.replace('\r', "");
    }

    assert_eq!(expected, actual);
    temp_dir.close()?;
    Ok(())
}

#[test]
fn print_where() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "-s"])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .args(["--where", "001 == '040992918'"])
        .assert();

    let mut output = read_to_string(data_dir().join("minna.txt"))?;
    if cfg!(windows) {
        output = output.replace('\r', "");
    }

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(output))
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "-s"])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .args(["--where", "001 == '04099291X'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn print_skip_invalid() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "-s"])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty().not())
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("print")
        .arg(data_dir().join("DUMP.mrc.gz"))
        .assert();

    assert
        .failure()
        .code(1)
        .stdout(predicates::str::is_empty().not())
        .stderr(predicates::str::starts_with(
            "error: could not parse record (line 8",
        ));

    Ok(())
}

#[test]
fn print_limit() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "-l", "1"])
        .arg(data_dir().join("ada.mrc"))
        .arg(data_dir().join("ada.mrc"))
        .assert();

    let mut output = read_to_string(data_dir().join("ada.txt"))?;
    if cfg!(windows) {
        output = output.replace('\r', "");
    }

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(output))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn print_translit_nfc() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "--translit", "nfc"])
        .arg(data_dir().join("minna.mrc"))
        .assert();

    let mut output = read_to_string(data_dir().join("minna-nfc.txt"))?;
    if cfg!(windows) {
        output = output.replace('\r', "");
    }

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(output))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn print_translit_nfkc() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "--translit", "nfkc"])
        .arg(data_dir().join("minna.mrc"))
        .assert();

    let mut output = read_to_string(data_dir().join("minna-nfkc.txt"))?;
    if cfg!(windows) {
        output = output.replace('\r', "");
    }

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(output))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn print_translit_nfd() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "--translit", "nfd"])
        .arg(data_dir().join("minna.mrc"))
        .assert();

    let mut output = read_to_string(data_dir().join("minna-nfd.txt"))?;
    if cfg!(windows) {
        output = output.replace('\r', "");
    }

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(output))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn print_translit_nfkd() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["print", "--translit", "nfkd"])
        .arg(data_dir().join("minna.mrc"))
        .assert();

    let mut output = read_to_string(data_dir().join("minna-nfkd.txt"))?;
    if cfg!(windows) {
        output = output.replace('\r', "");
    }

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(output))
        .stderr(predicates::str::is_empty());

    Ok(())
}

compression_tests!(print_mnemonic_output);

fn print_mnemonic_output(compression: Compression) -> TestResult {
    let mut cmd = marc21_cmd();
    let temp_dir = TempDir::new().unwrap();
    let output = temp_dir.child(compressed("out.mrk", compression));

    let assert = cmd
        .arg("print")
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let actual = read_decompressed_to_string(output.path())?;

    let mut expected = read_to_string(data_dir().join("ada.mrk"))?;
    if cfg!(windows) {
        expected = expected.replace('\r', "");
    }

    assert_eq!(expected, actual);

    let mut cmd = marc21_cmd();
    let temp_dir = TempDir::new().unwrap();
    let output = temp_dir.child(compressed("out.txt", compression));

    let assert = cmd
        .args(["print", "--format", "mnemonic"])
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let actual = read_decompressed_to_string(output.path())?;

    let mut expected = read_to_string(data_dir().join("ada.mrk"))?;
    if cfg!(windows) {
        expected = expected.replace('\r', "");
    }

    assert_eq!(expected, actual);

    temp_dir.close()?;
    Ok(())
}
