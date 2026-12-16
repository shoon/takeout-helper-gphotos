// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ncdents, LLC.

pub mod app;
pub mod archive;
mod copy;
pub mod dedup;
pub mod exif;
pub mod manifest;
pub mod metadata;
pub mod organizer;
pub mod progress;
pub mod stats;
pub mod verify;

use std::sync::atomic::{AtomicBool, Ordering};

/// Global shutdown flag, set when the user presses Ctrl+C.
///
/// Long-running loops should sample this periodically and stop early when it is
/// set. Use [`is_shutdown`] to read it and [`install_shutdown_handler`] to wire
/// it up to the process signal handler.
pub static SHUTDOWN: AtomicBool = AtomicBool::new(false);

/// Returns `true` once a shutdown has been requested (Ctrl+C).
pub fn is_shutdown() -> bool {
    SHUTDOWN.load(Ordering::SeqCst)
}

/// Request a shutdown. Exposed mainly for tests and for callers embedding the
/// library that want to cancel a run.
pub fn request_shutdown() {
    SHUTDOWN.store(true, Ordering::SeqCst);
}

/// Install the handler that sets [`SHUTDOWN`] on Ctrl+C and, through the
/// `ctrlc` crate's `termination` feature, on SIGTERM and SIGHUP.
///
/// Idempotent: the underlying `ctrlc` crate allows exactly one handler per
/// process, so a second [`run`] in the same process (a test binary, or a
/// library consumer processing several takeouts) must not fail here. A failed
/// installation is not remembered as installed, so every call reports the real
/// error instead of the first failure being silently swallowed.
pub fn install_shutdown_handler() -> Result<(), ctrlc::Error> {
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    if INSTALLED.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let result = ctrlc::set_handler(|| {
        // A second signal means the user does not want to wait for the
        // graceful path. Files in the library are published only when
        // complete, and the next run removes any partial file left here.
        if SHUTDOWN.swap(true, Ordering::SeqCst) {
            progress::eprintln("\nSecond interrupt received, exiting now.");
            std::process::exit(130);
        }
        progress::println(
            "\nInterrupt received, stopping and saving progress. Press Ctrl+C again to exit at once.",
        );
    });
    if result.is_err() {
        INSTALLED.store(false, Ordering::SeqCst);
    }
    result
}

// Re-export commonly used items for integration testing and library consumers
pub use app::{AppConfig, REPORT_FILE_NAME, RunOutcome, parse_size_string, run};
pub use archive::{
    ArchiveError, ArchiveGroup, ExtractionSummary, create_temp_directory, detect_split_archives,
    find_archive_files,
};
pub use copy::{mtime_unix, set_mtime_unix};
pub use dedup::compute_file_hash;
pub use exif::{ExifBatchSummary, ExifError, escape_csv_field, unix_to_exif_datetime};
pub use manifest::{MANIFEST_FILE_NAME, Manifest, ManifestEntry, load_manifest, save_manifest};
pub use metadata::{
    GeoData, PhotoMetadata, Timestamp, derive_sidecar_target, find_media_files,
    find_media_files_with_stats, is_media_extension, load_metadata, pair_media_with_metadata,
};
pub use organizer::*;
pub use stats::{ProcessingStats, generate_summary};
pub use verify::{VerifyResult, verify_organized_files};
