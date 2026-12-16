// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ncdents, LLC.

use crate::dedup;
use crate::manifest::Manifest;
use indicatif::ProgressBar;
use log::{debug, error, info};
use rayon::prelude::*;
use std::path::{Path, PathBuf};

/// Result of the verification pass
#[derive(Debug, Default)]
pub struct VerifyResult {
    /// Number of files that passed verification
    pub verified: usize,
    /// Files that are in the manifest but missing from disk
    pub missing: Vec<PathBuf>,
    /// Files that exist but have a different hash than recorded
    pub mismatched: Vec<PathBuf>,
}

impl VerifyResult {
    /// Files that did not verify: missing plus mismatched.
    ///
    /// Any non-zero value here is a hard failure. A photo the library claims
    /// to hold is gone or corrupt.
    pub fn failures(&self) -> usize {
        self.missing.len() + self.mismatched.len()
    }
}

/// Verify that organized files match the manifest
pub fn verify_organized_files(output_dir: &Path, manifest: &Manifest) -> VerifyResult {
    verify_organized_files_inner(output_dir, manifest, None)
}

/// Verify organized files while advancing `progress` once for every manifest
/// entry examined.
///
/// The caller owns the bar and its style so it can be rendered alongside the
/// pipeline's overall progress indicator. This function sets its length and
/// position, but leaves finishing or clearing it to the caller.
pub fn verify_organized_files_with_progress(
    output_dir: &Path,
    manifest: &Manifest,
    progress: &ProgressBar,
) -> VerifyResult {
    progress.set_length(manifest.len() as u64);
    progress.set_position(0);
    verify_organized_files_inner(output_dir, manifest, Some(progress))
}

fn verify_organized_files_inner(
    output_dir: &Path,
    manifest: &Manifest,
    progress: Option<&ProgressBar>,
) -> VerifyResult {
    info!("Starting verification pass on {}", output_dir.display());

    // Hashing is the whole cost of this pass, so the entries are checked in
    // parallel like every other heavy phase.
    enum Check {
        Verified,
        Missing(PathBuf),
        Mismatched(PathBuf),
        NotChecked,
    }

    let entries: Vec<_> = manifest.entries().collect();
    let checks: Vec<Check> = entries
        .par_iter()
        .map(|entry| {
            if crate::is_shutdown() {
                return Check::NotChecked;
            }

            let output_path = entry.resolve(output_dir);
            let check = if !output_path.exists() {
                error!(
                    "Verification failed: missing file {}",
                    output_path.display()
                );
                Check::Missing(output_path)
            } else {
                match dedup::compute_file_hash(&output_path) {
                    Ok(hash) if hash == entry.hash => {
                        debug!("Verified: {}", output_path.display());
                        Check::Verified
                    }
                    Ok(hash) => {
                        error!(
                            "Verification failed: hash mismatch for {} (expected {}, got {})",
                            output_path.display(),
                            entry.hash,
                            hash
                        );
                        Check::Mismatched(output_path)
                    }
                    Err(e) => {
                        error!(
                            "Verification failed: could not hash {}: {}",
                            output_path.display(),
                            e
                        );
                        Check::Mismatched(output_path)
                    }
                }
            };

            if let Some(progress) = progress {
                progress.inc(1);
            }
            check
        })
        .collect();

    let mut verified = 0;
    let mut missing = Vec::new();
    let mut mismatched = Vec::new();
    let mut not_checked = 0usize;
    for check in checks {
        match check {
            Check::Verified => verified += 1,
            Check::Missing(path) => missing.push(path),
            Check::Mismatched(path) => mismatched.push(path),
            Check::NotChecked => not_checked += 1,
        }
    }
    if not_checked > 0 {
        info!(
            "Verification interrupted by shutdown request: {} entries were not checked",
            not_checked
        );
    }

    info!(
        "Verification complete: {} passed, {} missing, {} mismatched",
        verified,
        missing.len(),
        mismatched.len()
    );

    VerifyResult {
        verified,
        missing,
        mismatched,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_verify_success() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "hello").unwrap();

        let hash = dedup::compute_file_hash(&file_path).unwrap();
        let mut manifest = Manifest::default();
        manifest.record(temp_dir.path(), hash, &file_path).unwrap();

        let result = verify_organized_files(temp_dir.path(), &manifest);
        assert_eq!(result.verified, 1);
        assert!(result.missing.is_empty());
        assert!(result.mismatched.is_empty());
        assert_eq!(result.failures(), 0);
    }

    #[test]
    fn test_verify_missing() {
        let temp_dir = TempDir::new().unwrap();
        let mut manifest = Manifest::default();
        manifest
            .record(
                temp_dir.path(),
                "abc".to_string(),
                &temp_dir.path().join("nonexistent.txt"),
            )
            .unwrap();

        let result = verify_organized_files(temp_dir.path(), &manifest);
        assert_eq!(result.verified, 0);
        assert_eq!(result.missing.len(), 1);
        assert_eq!(result.failures(), 1);
    }

    /// A file that was edited or truncated after the run must be reported, not
    /// counted as verified.
    #[test]
    fn test_verify_detects_mismatched_content() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "original").unwrap();

        let hash = dedup::compute_file_hash(&file_path).unwrap();
        let mut manifest = Manifest::default();
        manifest.record(temp_dir.path(), hash, &file_path).unwrap();

        fs::write(&file_path, "tampered").unwrap();

        let result = verify_organized_files(temp_dir.path(), &manifest);
        assert_eq!(result.verified, 0);
        assert_eq!(result.mismatched, vec![file_path]);
        assert_eq!(result.failures(), 1);
    }

    #[test]
    fn verification_progress_counts_every_examined_entry() {
        let temp_dir = TempDir::new().unwrap();
        let good_path = temp_dir.path().join("good.txt");
        fs::write(&good_path, "good").unwrap();

        let mut manifest = Manifest::default();
        manifest
            .record(
                temp_dir.path(),
                dedup::compute_file_hash(&good_path).unwrap(),
                &good_path,
            )
            .unwrap();
        manifest
            .record(
                temp_dir.path(),
                "missing-hash".to_string(),
                &temp_dir.path().join("missing.txt"),
            )
            .unwrap();

        let progress = ProgressBar::hidden();
        let result = verify_organized_files_with_progress(temp_dir.path(), &manifest, &progress);

        assert_eq!(progress.length(), Some(2));
        assert_eq!(progress.position(), 2);
        assert_eq!(result.verified, 1);
        assert_eq!(result.missing.len(), 1);
    }
}
