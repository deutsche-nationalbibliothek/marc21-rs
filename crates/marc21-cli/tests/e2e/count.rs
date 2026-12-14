use crate::prelude::*;

#[test]
fn count_stdout() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert =
        cmd.arg("count").arg(data_dir().join("ada.mrc")).assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("1\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

compression_tests!(count_input);

fn count_input(compression: Compression) -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .arg(data_file("DUMP.mrc", compression))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("7\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_multiple_files() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .arg(data_dir().join("ada.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("8\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

compression_tests!(count_output);

fn count_output(compression: Compression) -> TestResult {
    let temp_dir = TempDir::new()?;
    let output = temp_dir.child(compressed("count.txt", compression));

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count"])
        .arg(data_dir().join("ada.mrc"))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    let actual = read_decompressed_to_string(output.path())?;

    assert_eq!(actual, "1\n");
    temp_dir.close()?;
    Ok(())
}

#[test]
fn count_where() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .args(["--where", "075{ b == 'p' && 2 == 'gndgen' }"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("4\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_skip_invalid() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("count")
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
        .args(["count", "-s"])
        .arg(data_dir().join("invalid.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("0\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_limit() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "--limit", "2"])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .arg(data_dir().join("ada.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("2\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_filter_normalization_nfc() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["--filter-normalization", "nfc"])
        .arg(data_dir().join("minna.mrc"))
        .args(["--where", "100/1#.t == 'Minna von Barnhelm'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("1\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_filter_normalization_nfkc() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["--filter-normalization", "nfkc"])
        .arg(data_dir().join("minna.mrc"))
        .args(["--where", "100/1#.t == 'Minna von Barnhelm'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("1\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_filter_normalization_nfd() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["--filter-normalization", "nfd"])
        .arg(data_dir().join("minna.mrc"))
        .args(["--where", "678.b == 'Epoche: Aufklärung'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("1\n"))
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .arg(data_dir().join("minna.mrc"))
        .args(["--where", "678.b == 'Epoche: Aufklärung'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("0\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_filter_normalization_nfkd() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["--filter-normalization", "nfkd"])
        .arg(data_dir().join("minna.mrc"))
        .args(["--where", "678.b == 'Epoche: Aufklärung'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("1\n"))
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .arg(data_dir().join("minna.mrc"))
        .args(["--where", "678.b == 'Epoche: Aufklärung'"])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("0\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_allow_list() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["-A", data_dir().join("ALLOW1.txt").to_str().unwrap()])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("2\n"))
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["-A", data_dir().join("ALLOW0.txt").to_str().unwrap()])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("0\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}

#[test]
fn count_deny_list() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["-D", data_dir().join("ALLOW1.txt").to_str().unwrap()])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("5\n"))
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .args(["count", "-s"])
        .args(["-D", data_dir().join("ALLOW0.txt").to_str().unwrap()])
        .arg(data_dir().join("DUMP.mrc.gz"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq("7\n"))
        .stderr(predicates::str::is_empty());

    Ok(())
}
