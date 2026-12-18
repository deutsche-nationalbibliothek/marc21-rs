//! Decompression with the reference tools `gzip` and `zstd`, to check
//! compressed data against them. Shared by the tests of `marc21` and
//! `marc21-cli` through symlinks (`tests/api/reference_tools.rs` and
//! `tests/e2e/reference_tools.rs` in their crates).

use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::thread;

use marc21::io::Compression;

/// Environment variable that, set to a non-empty value other than `0`,
/// skips the checks against the reference tools.
const SKIP_VAR: &str = "MARC21_SKIP_REFERENCE_TOOLS";

/// Decompresses `data` with the reference tool of `compression`
/// (`gzip` or `zstd`). Returns `None` without compression or if
/// [`SKIP_VAR`] is set.
///
/// # Panics
///
/// Panics if the tool isn't installed or fails.
pub(crate) fn decompress(
    data: &[u8],
    compression: Compression,
) -> io::Result<Option<Vec<u8>>> {
    let program = match compression {
        Compression::Gzip => "gzip",
        Compression::Zstd => "zstd",
        _ => return Ok(None),
    };

    if std::env::var_os(SKIP_VAR)
        .is_some_and(|v| !v.is_empty() && v != "0")
    {
        return Ok(None);
    }

    let mut child = match Command::new(program)
        .args(["-d", "-c"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) if e.kind() == io::ErrorKind::NotFound => panic!(
            "`{program}` not found: install it, or set {SKIP_VAR}=1 to \
             skip the checks against `gzip` and `zstd`"
        ),
        Err(e) => return Err(e),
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

    Ok(Some(output.stdout))
}
