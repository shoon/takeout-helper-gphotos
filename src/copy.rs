// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ncdents, LLC.

//! One copy loop shared by extraction and placement.
//!
//! Callers need three things `std::io::copy` cannot give them: which side of
//! the copy failed (a corrupt archive entry is recoverable, a failing output
//! disk is not), a prompt reaction to a shutdown request in the middle of a
//! multi-gigabyte file, and a content hash taken from the bytes in flight.

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

/// Buffer size for the copy loop. Large enough for blake3's wide SIMD paths.
const COPY_BUFFER_BYTES: usize = 256 * 1024;

/// Why a copy stopped early.
#[derive(Debug)]
pub(crate) enum CopyError {
    /// The source could not be read (for an archive entry: corrupt data).
    Read(io::Error),
    /// The destination could not be written.
    Write(io::Error),
    /// A shutdown was requested while the copy was running.
    Interrupted,
}

impl CopyError {
    /// Flatten into an `io::Error` for callers that do not care which side
    /// failed.
    pub(crate) fn into_io(self) -> io::Error {
        match self {
            CopyError::Read(e) | CopyError::Write(e) => e,
            CopyError::Interrupted => io::Error::new(
                io::ErrorKind::Interrupted,
                "interrupted by shutdown request",
            ),
        }
    }
}

/// Copy `reader` into `writer`, optionally hashing the bytes on the way.
///
/// Samples the shutdown flag once per buffer, so Ctrl+C takes effect within one
/// buffer of I/O instead of after the current file.
pub(crate) fn copy_stream<R: Read + ?Sized, W: Write + ?Sized>(
    reader: &mut R,
    writer: &mut W,
    mut hasher: Option<&mut blake3::Hasher>,
) -> Result<u64, CopyError> {
    let mut buffer = vec![0u8; COPY_BUFFER_BYTES];
    let mut total = 0u64;

    loop {
        if crate::is_shutdown() {
            return Err(CopyError::Interrupted);
        }
        let read = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(CopyError::Read(e)),
        };
        writer
            .write_all(&buffer[..read])
            .map_err(CopyError::Write)?;
        if let Some(hasher) = hasher.as_deref_mut() {
            hasher.update(&buffer[..read]);
        }
        total += read as u64;
    }

    writer.flush().map_err(CopyError::Write)?;
    Ok(total)
}

/// Set a file's modification time to `seconds` (plus `nanos`) since the Unix
/// epoch. Times before 1970 are negative.
///
/// Uses only `std`, through a handle opened for writing, which every platform
/// accepts for changing timestamps. A time the platform cannot represent is
/// an error, never a panic: archive entries supply these values.
pub fn set_mtime_unix(path: &Path, seconds: i64, nanos: u32) -> io::Result<()> {
    let unrepresentable = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("modification time {seconds} is out of range"),
        )
    };
    let whole = Duration::from_secs(seconds.unsigned_abs());
    let time = if seconds >= 0 {
        UNIX_EPOCH.checked_add(whole)
    } else {
        UNIX_EPOCH.checked_sub(whole)
    }
    .and_then(|time| time.checked_add(Duration::from_nanos(u64::from(nanos))))
    .ok_or_else(unrepresentable)?;

    fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .set_modified(time)
}

/// A file's modification time in whole seconds since the Unix epoch.
pub fn mtime_unix(path: &Path) -> io::Result<i64> {
    let modified = fs::metadata(path)?.modified()?;
    Ok(match modified.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_secs() as i64,
        Err(before) => -(before.duration().as_secs() as i64),
    })
}

/// Run `work`, converting a panic into an error message.
///
/// The EXIF parser and the organizer run once per file on worker threads. A
/// panic in either must cost one file, not the whole run.
pub(crate) fn catch_panic<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
        Ok(value) => Ok(value),
        Err(payload) => {
            let message = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_else(|| "unknown panic".to_string());
            Err(format!("internal error (panic): {message}"))
        }
    }
}

/// Replace control characters so untrusted names cannot drive the terminal.
///
/// Archive entry names reach log lines and status messages. An escape byte in
/// one of them would otherwise be interpreted by the terminal. Newlines and
/// tabs are kept because log messages use them on purpose.
pub(crate) fn sanitize_for_terminal(text: &str) -> std::borrow::Cow<'_, str> {
    let is_unsafe = |c: char| c.is_control() && c != '\n' && c != '\t';
    if !text.chars().any(is_unsafe) {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(
        text.chars()
            .map(|c| if is_unsafe(c) { '\u{fffd}' } else { c })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FailingReader;
    impl Read for FailingReader {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::new(io::ErrorKind::InvalidData, "bad checksum"))
        }
    }

    struct FailingWriter;
    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("disk on fire"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn copy_stream_copies_and_hashes() {
        let data = vec![7u8; COPY_BUFFER_BYTES * 2 + 13];
        let mut out = Vec::new();
        let mut hasher = blake3::Hasher::new();
        let copied = copy_stream(&mut data.as_slice(), &mut out, Some(&mut hasher)).unwrap();
        assert_eq!(copied, data.len() as u64);
        assert_eq!(out, data);
        assert_eq!(hasher.finalize(), blake3::hash(&data));
    }

    #[test]
    fn copy_stream_reports_which_side_failed() {
        let mut out = Vec::new();
        assert!(matches!(
            copy_stream(&mut FailingReader, &mut out, None),
            Err(CopyError::Read(_))
        ));
        assert!(matches!(
            copy_stream(&mut [1u8, 2, 3].as_slice(), &mut FailingWriter, None),
            Err(CopyError::Write(_))
        ));
    }

    #[test]
    fn mtime_roundtrips_including_before_1970_and_never_panics() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        std::fs::write(&path, "x").unwrap();
        for seconds in [1_434_369_600i64, 0, -86_400] {
            set_mtime_unix(&path, seconds, 0).unwrap();
            assert_eq!(mtime_unix(&path).unwrap(), seconds);
        }
        // Extreme values come from archive headers. Whether the platform can
        // store them varies; what matters is that they never panic.
        let _ = set_mtime_unix(&path, i64::MAX, 999_999_999);
        let _ = set_mtime_unix(&path, i64::MIN, 0);
    }

    #[test]
    fn catch_panic_turns_a_panic_into_an_error() {
        assert_eq!(catch_panic(|| 5).unwrap(), 5);
        let error = catch_panic(|| -> u8 { panic!("mangled box") }).unwrap_err();
        assert!(error.contains("mangled box"));
    }

    #[test]
    fn terminal_sanitizer_replaces_escape_bytes() {
        assert_eq!(sanitize_for_terminal("plain name.jpg"), "plain name.jpg");
        assert_eq!(
            sanitize_for_terminal("a\x1b[31mRED\x07.jpg\nnext\tline"),
            "a\u{fffd}[31mRED\u{fffd}.jpg\nnext\tline"
        );
    }
}
