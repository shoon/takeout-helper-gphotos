# Organization, duplicates, and resume

The organizer never overwrites an existing destination. Layout selection
changes where files are placed; it does not weaken collision or content checks.

## Output layouts

| Layout | Result |
| --- | --- |
| `date` | `<output>/YYYY/MM/filename` |
| `album` | `<output>/<album>/filename`; non-album files fall back to `YYYY/MM` |
| `flat` | `<output>/filename` |
| `date-album` | primary `YYYY/MM` copy for every file plus an album copy for album members |

`date` is the default. `date-album` is the safest choice when album browsing
matters because the chronological tree remains complete independently of album
folders.

## Album identification

An album is inferred from the folder surrounding a media file inside the
Takeout tree. Google's own buckets, such as `Photos from 2024`, `Archive`,
`Trash`, `Bin`, `Locked Folder`, `Failed Videos`, and `Untitled`, are not treated
as user albums.

Album names are untrusted path data. Separators and Windows-illegal characters
become `_`, leading dots and trailing dots or spaces are removed, names are
limited to 100 bytes without splitting UTF-8, and structural collisions are
renamed. Examples include bare years, `unknown-date`, `temp` (the default
scratch parent), and Windows device names such as `CON`.

A media file whose name is a Windows device name, such as `CON.jpg`, is stored
as `CON_file.jpg` on every platform.

If sanitization leaves no useful name, the file falls back to its dated path.

## Name collisions and duplicates

Destination names are claimed atomically, which matters because organization is
parallel. When a candidate already exists:

1. file sizes are compared;
2. if sizes match and de-duplication is enabled, both files are hashed with
   BLAKE3;
3. identical content is skipped and counted as a duplicate; and
4. different content takes the next available `_1`, `_2`, and so on.

A source named `IMG_0001.jpg` therefore becomes `IMG_0001_1.jpg` only when the
existing `IMG_0001.jpg` contains different bytes. Nothing is overwritten.

`--no-dedup` skips the content comparison and always advances to a numbered
name on collision.

## Resume manifest

Successful placements are recorded in:

```text
<output>/.gphotos-manifest.json
```

Each primary media destination is recorded with two BLAKE3 hashes: the hash of
the organized file, and the hash the source file had when it came out of the
archive, before the program wrote any metadata into it. Paths are stored
relative to the output library, not relative to the directory where the command
happened to run. This keeps the manifest usable after the library is moved or
the command is launched from another directory. The manifest also records the
layout of the run that created it.

The current manifest format records each output path separately. Two files with
identical bytes but different names therefore remain two verification targets.
Existing version 1 manifests are loaded automatically and are saved in the
current format after a successful run. Version 1 could retain only one path for
each content hash, so it cannot reconstruct other names that had identical
bytes. After upgrading from version 0.1.0, run once with `--force --verify` to
rebuild a complete version 2 manifest. Existing byte-identical output files are
reused and are not copied again.

On the next run, a source file is skipped only when both conditions are true:

- its source hash exists in the manifest; and
- the recorded output path still exists.

Because the match uses the source hash, a later run with a different
`--timezone`, or with a newer release that writes metadata differently, still
recognizes every file and does not add `_1` copies. The files already in the
library keep the metadata that the earlier run wrote. To rewrite metadata with
new settings, organize into an empty output directory.

Manifest versions 1 and 2 hold no source hashes. For their entries the program
matches on the content of the extracted file after the metadata phase, as
earlier releases did, and adds the source hash to each entry it matches. The
program saves every manifest in version 3 form.

If the output file was deleted, it is processed again. The program saves the
manifest through a sibling temporary file every 60 seconds during organization
and on normal completion, failure, Ctrl+C, SIGTERM, and SIGHUP.

One case overrides the match. If an earlier run placed a file without a sidecar
date (by file time, or under `unknown-date/`) and the current run finds a
sidecar date for it, the program files the file again under that date. This
happens when you add an archive part that holds the missing sidecar. The
program leaves the older copy in place and reports it under `superseded-copy`.

A resumed file still receives the copies that the current options ask for. If
you add `--copy-sidecars` or switch to `--organize date-album` on a later run,
the program adds the missing sidecars and album copies for files that an
earlier run placed. It makes each album copy from the organized file, so the
two copies match.

Resume never moves a file. If you switch between `date`, `album`, and `flat`,
files from earlier runs stay where they are, only new files follow the new
layout, and the program prints a warning that names both layouts. To rebuild a
library in another layout, organize into an empty output directory.

`--force` ignores resume entries for the current run. Deleting the manifest is
also safe, but every input file must then be reconsidered. Do not combine
either with a changed `--timezone` on an existing library: without the resume
match, an image whose embedded date text changed counts as different content
and receives a `_1` name.

## Verification

`--verify` re-hashes every primary media path recorded by the manifest, on all
worker threads. The verification stage has its own per-file progress counter.
It reports:

- `missing` when the path no longer exists; and
- `mismatched` when the bytes no longer match the recorded hash.

Either condition produces exit code `1` and a `verify-failed` CSV row. In
`date-album` mode, verification checks the primary dated copy.

## Sidecars

`--copy-sidecars` places JSON next to the final media destination. Google's
supplemental suffix is preserved when possible. If a media collision adds `_1`,
the copied JSON follows the renamed media so the pair remains obvious.

A sidecar-copy failure is a warning because the media itself is already in
place. It appears under `organize-warning` in the CSV report.

## Derivatives

Google-generated names such as `-edited`, localized edited suffixes, `-pano`,
`-collage`, `-effects`, `-animation`, `-movie`, `-mix`, and `-smile` can be
excluded with `--skip-derivatives`.

The option is off by default because it relies on filenames and can match a name
you chose yourself. Dry-run counts the files that would be skipped.

## Unknown dates

Files with no sidecar timestamp, Live Photo match, or plausible preserved
filesystem time go to:

```text
<output>/unknown-date/
```

They also receive `unknown-date` CSV rows. The current time is never substituted
because doing so would silently misfile the photo.

## Dates from file times

A file with no sidecar date and no Live Photo match is filed by the
modification time that the archive stored for it, when that time is plausible.
That time is only as good as what the archive holds: it can be the capture
time, the upload time, or the export time. The program counts these files in
the summary under "dated by file time only" and writes a `date-from-file-time`
CSV row with the destination of each one, so you can check them.
