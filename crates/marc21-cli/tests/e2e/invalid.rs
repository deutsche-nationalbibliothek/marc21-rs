use std::fs;

use crate::prelude::*;

#[test]
fn invalid_stdout() -> TestResult {
    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("invalid")
        .arg(data_dir().join("ada.mrc"))
        .arg(data_dir().join("invalid.mrc"))
        .arg(data_dir().join("ada.mrc.gz"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::ord::eq(fs::read(
            data_dir().join("invalid.mrc"),
        )?))
        .stderr(predicates::str::is_empty());

    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("invalid")
        .arg(data_dir().join("ada.mrc.gz"))
        .arg(data_dir().join("minna.mrc"))
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    Ok(())
}

compression_tests!(invalid_output);

fn invalid_output(compression: Compression) -> TestResult {
    let temp_dir = TempDir::new()?;
    let output = temp_dir.child(compressed("invalid.mrc", compression));

    let mut cmd = marc21_cmd();
    let assert = cmd
        .arg("invalid")
        .arg(data_file("DUMP.mrc", compression))
        .args(["-o", output.to_str().unwrap()])
        .assert();

    assert
        .success()
        .code(0)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::is_empty());

    assert_eq!(
        fs::read(data_dir().join("invalid.mrc"))?,
        read_decompressed(output.path())?,
    );

    temp_dir.close()?;
    Ok(())
}
