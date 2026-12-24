# Changelog

All notable changes to this project will be documented here. Releases follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.1] - 2026-12-24

- Update walkdir to 3.1.1, which walks directories relative to open parent
  directories, so a folder renamed or swapped for a symbolic link mid-scan can
  no longer redirect it.
- Update tar to 0.4.47, ctrlc to 3.5.4, tzf-rs to 2.3.1 and libc to 0.2.192.
- Refresh third-party notices for the updated dependency set.

## [0.2.0] - 2026-12-16

- Publish each library file under its final name only when it is complete. The
  organizer writes to a hidden `.gphotos-partial-*` file first, so a killed run
  can no longer leave a truncated photo that later runs keep. The next run
  deletes leftover partial files and warns about leftover scratch directories.
- Handle SIGTERM and SIGHUP like Ctrl+C, stop in the middle of an extraction
  or library copy instead of after the current file, and exit at once on a
  second Ctrl+C.
- Save the resume manifest every 60 seconds during organization, and flush it
  to disk before the rename.
- Delete an archive entry that fails during extraction and keep extracting. A
  corrupt ZIP entry, or an entry whose name the filesystem rejects, now costs
  that entry only, appears in the report as `archive-entry-failed`, and counts
  as a failure. Earlier releases organized the corrupt file and dropped the
  rest of the archive.
- Pair a media file with its sidecar when the two sit in different archive
  parts, when exactly one other part holds a sidecar with that name and no
  other media file wants it. Report the ambiguous cases as `sidecar-ambiguous`.
- File a photo again under its sidecar date when an earlier run placed it
  without one, and report the older copy as `superseded-copy`.
- Count orphan sidecars in folders that hold no media, list every orphan in the
  report as `orphan-sidecar`, and log only the first five.
- Contain a panic in the EXIF parser or the organizer to the one file that
  caused it. A malformed HEIC no longer aborts the run.
- Patch the vendored `little_exif`: return an error for a HEIC without an
  `iinf` box, and check declared tag and RIFF chunk sizes against the remaining
  input before allocating.
- Match resume on the hash a file had when it left the archive (manifest
  version 3). A different `--timezone` or a release that writes metadata
  differently no longer adds a `_1` copy of every image. Version 1 and 2
  manifests still load.
- Add sidecar and album copies for resumed files when a later run asks for
  them, and warn when the requested layout differs from the library's layout.
- Lock the output directory for the length of a run, so a second run on the
  same library stops with an error.
- Place primary copies with a hard link when scratch and output share a
  filesystem and `--keep-temp` is not set. This removes one full copy of the
  library from the run's I/O and disk needs. Other cases still copy.
- Remove `<output>/temp` when it is empty at the end of a run, and remove an
  output directory that a dry run itself created.
- Count files dated only by the archive's file time, and list them in the
  report as `date-from-file-time`.
- Embed `creationTime` as the date when a sidecar has no usable
  `photoTakenTime`, matching the date the organizer files by. Upgrade note: on
  the first run against a library from an earlier release, an image whose
  sidecar has only `creationTime` gets new embedded bytes, no longer matches
  its version 2 manifest entry, and receives a `_1` copy.
- Leave images over 512 MiB unrewritten (modification time only, reported as
  `exif-skipped-large`), because the EXIF writer holds a whole image in memory.
- Stop an archive when the scratch volume is nearly full.
- Write report sources as `<archive file>:<path inside the archive>`.
- Reject invalid, zero, and negative `--max-file-size`, `--max-archive-size`,
  and `--max-files` values as usage errors (exit code 2).
- Replace control characters in log and status lines, so a crafted archive
  entry name cannot send escape sequences to the terminal.
- Neutralize CSV fields that start with a tab or carriage return.
- Give media files named after Windows devices (`CON.jpg`) a `_file` suffix,
  and albums named `temp` an `_album` suffix.
- Keep discovering archives when one path under `--input` is unreadable.
- Hash `--verify` targets on all worker threads.
- Show bytes written and elapsed time during extraction.
- Grant `contents: write` only to the publish job of the release workflow, and
  attach build provenance attestations to release archives.
- Update chrono to 0.4.46, rand to 0.10.5, serde to 1.0.230, and filetime to
  0.2.30, and refresh third-party notices.
- Set and read file modification times with the standard library. filetime
  0.2.30 deprecates the functions the project used; filetime remains only as a
  dependency of tar.

## [0.1.6] - 2026-12-11

- Fix a crash while pairing media with sidecars when a file name contains
  non-English letters (#20).

## [0.1.5] - 2026-12-11

- Update serde_json to 1.0.157, resolving RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650.
- Update zip to 9.7.3, tzf-rs to 2.3.0 and its bundled timezone boundary
  data, flate2 to 1.1.11, log to 0.4.35, and rand to 0.10.4.
- Update the dependency-review action to 5.0.1.
- Refresh third-party notices for the updated dependency set.
- Simplify the archive path depth check flagged by clippy's `needless_bool`
  lint on current stable Rust.

## [0.1.4] - 2026-10-31

- Update zip to 9.2.0, resolving RUSTSEC-2026-0367, RUSTSEC-2026-0368, and
  RUSTSEC-2026-0369, and pulling in zstd 0.14.3, zstd-safe 8.2.0, and
  zstd-sys 2.1.2, which resolve RUSTSEC-2026-0391, RUSTSEC-2026-0398,
  RUSTSEC-2026-0403, and RUSTSEC-2026-0410.
- Update ctutils to 0.4.7, resolving RUSTSEC-2026-0385.
- Skip and report Zip entries whose names cannot be decoded instead of
  aborting the archive.
- Update tzf-rs to 2.1.3 and its bundled timezone boundary data.
- Update serde_json to 1.0.154, rand to 0.10.3, and thiserror to 2.0.21.
- Update the release workflow's upload-artifact (7.0.2) and download-artifact
  (8.0.2) actions.
- Refresh third-party notices for the updated dependency set.
- Allow publishing a release by running the Release workflow manually on
  `main`; it tags the Cargo version after all builds succeed.
- Replace `AtomicU64::fetch_update`, deprecated on current stable Rust, with
  an equivalent compare-exchange loop.

## [0.1.3] - 2026-09-23

- Update tzf-rs to 2.1.2 and its bundled timezone boundary data.
- Update clap, clap_builder, and clap_derive to 4.6.7.
- Refresh third-party notices for the updated dependency set.

## [0.1.2] - 2026-09-01

- Print one GitHub Sponsors link after successful real runs, while keeping it
  out of dry-run, interrupted, empty-input, and failure summaries.
- Document installation through the `shoon/tap` Homebrew tap and the `shoon`
  Scoop bucket alongside manual release downloads.

## [0.1.1] - 2026-09-01

- Extract parallel Takeout shards into isolated scratch subtrees so repeated
  paths cannot race and every media file stays with the sidecar from its own
  shard; repeated names within one archive are still preserved as numbered
  siblings instead of truncating an earlier entry.
- Atomically account for space other archives have already reserved when
  parallel extractions run their pre-flight disk-space checks.
- Delete a stale `takeout-helper-report.csv` when a later run finishes with
  nothing to report.
- Keep a metadata write counted as successful when the embedded write worked
  and only the follow-up modification-time update failed.
- Share one set of Live Photo extension lists between sidecar pairing, the
  Live Photo date map, and date resolution, so PNG stills and M4V/3GP videos
  are covered everywhere.
- List undated files in the CSV report for every layout and on resumed runs,
  and describe their destinations accurately for date, album, flat, and dry-run
  layouts.
- Report a failed Ctrl+C handler installation as a warning instead of
  aborting, and let a later attempt see the real error.

- Coordinate progress bars, status messages, and logs through one terminal
  renderer so Windows window resizing and warnings do not overwrite live rows.
- Replace graphical bars with compact animated spinners, numbered processing
  steps, task percentages when a total is known, and item counts that remain
  short when a terminal window is resized.
- Use one aggregate extraction row instead of one live row per archive, and
  clear completed detail rows instead of leaving stale cursor positions behind.
- Make `-v` show useful phase-level information, reserve per-file diagnostics
  for `-vv`, and hide animated progress when debug or trace logs are active.

- Show preparation, archive discovery, extraction, media discovery, sidecar
  pairing, Live Photo indexing, metadata writing, organization, verification,
  and finalization in the progress display.
- Show per-file verification progress while the finished library is re-hashed.
- Record every organized media path in the resume manifest, even when multiple
  files have identical content, and store paths relative to the output library.
- Load existing version 1 manifests while writing the corrected version 2
  format.
- Identify orphan sidecars and successful fresh EXIF replacements more clearly
  in warnings and the run summary.

## [0.1.0] - 2026-08-28

Initial public release.

- Extract ZIP, TGZ, and TAR.GZ Google Photos Takeout archives with path and size
  limits.
- Restore image EXIF, filesystem timestamps, and QuickTime video dates from
  JSON sidecars.
- Organize by date, album, flat layout, or date plus album copies.
- Resume interrupted runs, de-duplicate by content, copy sidecars, and verify
  output through a BLAKE3 manifest.
- Add cross-platform release archives, checksums, dependency auditing, security
  policy, focused documentation, and Apache-2.0 licensing.

[Unreleased]: https://github.com/shoon/takeout-helper-gphotos/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/shoon/takeout-helper-gphotos/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/shoon/takeout-helper-gphotos/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/shoon/takeout-helper-gphotos/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/shoon/takeout-helper-gphotos/releases/tag/v0.1.0
