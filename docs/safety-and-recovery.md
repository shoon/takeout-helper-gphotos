# Safety and recovery

The program handles untrusted archive structures and personal media. It expects
malformed entries, duplicate names, interruptions, full disks, and pre-existing
output files.

## What is and is not modified

Input archives are opened for reading and never rewritten. Metadata changes are
made only to extracted scratch copies. Organized output is newly created; an
existing destination is compared or bypassed with a numbered name, never
overwritten.

Do not use the output directory as the only copy of a library. Keep the Takeout
downloads and make an independent backup after inspecting the result.

## Extraction confinement

Every run creates a uniquely named `gphotos-takeout-<random>` child under the
selected scratch parent. Archive names are lexically normalized and must remain
inside the canonical scratch root.

The extractor rejects or skips:

- `..` traversal components;
- absolute paths and platform path prefixes;
- names beyond the path-length or depth guard;
- tar symlinks, hard links, devices, and FIFOs; and
- entries beyond configured count or byte limits.

An entry that fails while the extractor writes it never reaches the library. A
ZIP entry with a checksum error, or an entry whose name the scratch filesystem
cannot store, costs that one entry: the extractor deletes the partial file,
adds an `archive-entry-failed` row to the report, counts a failure, and
continues with the next entry. A read error inside a tar stream, a full disk,
or a failing output disk ends that archive. In every case the extractor deletes
the file it was writing.

The extractor also stops an archive when the scratch volume has less free space
than the next entry needs plus a 64 MiB reserve.

The per-file limit is enforced with a bounded reader against bytes actually
written. The total limit accumulates actual output bytes. Declared ZIP sizes are
also pre-scanned for an early disk-space and compression-ratio warning.

## Default limits

| Guard | Default |
| --- | --- |
| Entries per archive | 100,000 |
| Uncompressed bytes per file | 50 GiB |
| Uncompressed bytes per archive | 100 GiB |
| JSON sidecar size | 16 MiB, fixed |
| Extracted path length | 1,024 bytes/OS string units |
| Archive path depth | 100 components |

Command-line byte limits may be lowered or raised. The sidecar, path, and depth
guards are fixed safety boundaries.

## Atomic metadata and manifest writes

Image EXIF and QuickTime video updates are written to a sibling temporary copy.
The result is validated before replacement. If parsing or verification fails,
the original extracted file remains intact. If the EXIF parser hits an internal
error on a malformed file, the program records an `exif` failure for that one
file and continues the run.

The EXIF writer holds a whole image in memory. For an image larger than
512 MiB, the program leaves the contents as they are, sets the modification
time, and adds an `exif-skipped-large` row to the report.

The resume manifest uses the same temporary-file-then-rename pattern, and the
program flushes the new file to disk before the rename. A crash during
serialization should not leave half a JSON document that silently disables
resume. During organization the program saves the manifest every 60 seconds.

## Output placement

The organizer gives a file its final library name only after it has written
the whole file.

When the scratch tree and the output share a filesystem, and `--keep-temp` is
not set, the organizer publishes each primary copy with a hard link to the
extracted file. A hard link moves no bytes and fails if the name already
exists.

In every other case (a different filesystem, a filesystem without hard links,
album copies, sidecar copies, or `--keep-temp`) the organizer copies the bytes
into a hidden `.gphotos-partial-*` file in the destination folder. It then
publishes that file under the final name with a hard link, which cannot replace
an existing file, and removes the partial name. On a filesystem without hard
links (exFAT, some network shares) the organizer claims the final name with an
empty file and renames the partial file over it. A kill between those two steps
leaves an empty file under the final name; `--verify` does not cover it,
because the manifest has no record of it.

If the process dies during a copy, the library holds at most a
`.gphotos-partial-*` file. The next run deletes such files at startup.

The organizer does not read a copy back after it writes it and does not force
each file to disk. Use `--verify` to re-hash the finished library.

BLAKE3 hashing determines byte identity for duplicate handling, manifest
records, and final verification.

## One run per output directory

A run locks `<output>/.gphotos.lock` until it ends. A second run on the same
output directory stops at once with an error. A dry run writes nothing into the
output and takes no lock.

## Dry run

`--dry-run` exercises discovery, extraction, pairing, date resolution, layout,
collision planning, duplicate detection, album planning, and sidecar planning.
It does not write metadata, a manifest, a report, or any library file.

Scratch extraction is still real and needs disk space. With the default scratch
location, the dry run extracts into `<output>/temp` while it runs. Unless
`--keep-temp` is set, the program deletes the generated scratch child at the
end, then removes `<output>/temp` and an output directory that the dry run
itself created, so nothing remains.

## Interrupted runs

Press Ctrl+C once and allow the current operation to stop. During extraction
and during a library copy, the program stops in the middle of a file and
deletes the file it was writing. A metadata write, a hash, or a verification
read of one file runs to its end first. The program then records the
interruption, saves the manifest and report where possible, and exits 130. SIGTERM and SIGHUP follow the same path. A second
Ctrl+C exits at once without saving.

A forced kill, a power loss, or an out-of-memory kill gives the program no
chance to clean up. The library still holds only complete files, because the
program publishes a file under its final name only after it has written all of
it, with the exception described under "Output placement" for filesystems
without hard links. The manifest on disk is at most one save interval old. The next run deletes
leftover `.gphotos-partial-*` files and warns about leftover scratch
directories.

Repeat the same command to resume. Content already recorded at an existing
output path is skipped. If interruption occurred before a particular placement
was recorded, the normal collision and duplicate rules handle it again without
overwriting existing files.

## Full disk or partial failure

Do not delete the source downloads. Free space or move the scratch parent to a
larger volume, then repeat the command. Review `takeout-helper-report.csv` and
the summary. The tool can complete useful work and still return exit code 1
when some files failed.

Use `--verify` after recovery. A missing or mismatched manifest target is a hard
failure and remains visible in the CSV report.

## Privacy

Sidecars can contain descriptions, timestamps, filenames, GPS coordinates, and
account-related context. Info and debug logs can contain local paths, media
filenames, and GPS coordinates used for timezone resolution. Redact these and
CSV reports before sharing diagnostics, and remove retained scratch directories
when they are no longer needed.

Report a safety-boundary failure privately through [SECURITY.md](../SECURITY.md).
