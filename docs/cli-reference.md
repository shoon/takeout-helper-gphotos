# CLI reference

```text
takeout-helper-gphotos --input <DIR> --output <DIR> [OPTIONS]
```

`--input` and `--output` are required named flags. Values shown as defaults
below describe the current release.

## Required paths

| Option | Meaning |
| --- | --- |
| `-i`, `--input <DIR>` | Directory containing Takeout ZIP/TGZ/TAR.GZ archives |
| `-o`, `--output <DIR>` | Organized library destination; created when missing |

## Discovery and scratch space

| Option | Meaning |
| --- | --- |
| `-r`, `--recursive` | Search below the input directory instead of only its root |
| `-t`, `--temp-dir <DIR>` | Scratch parent; default `<output>/temp` |
| `--keep-temp` | Retain the generated scratch child after the run |

The scratch parent is never deleted. A unique `gphotos-takeout-<random>` child
is created inside it, and only that child is eligible for automatic cleanup.

## Processing

| Option | Meaning |
| --- | --- |
| `-j`, `--jobs <N>` | Worker threads; default one per logical CPU. Try `2` for a hard drive or network share |
| `--dry-run` | Plan without EXIF writes, output copies, manifest, or report |
| `--organize <LAYOUT>` | `date`, `album`, `flat`, or `date-album`; default `date` |
| `--force` | Ignore resume matches and reconsider every input file. Not needed to add sidecar or album copies; a resumed run adds those |
| `--no-dedup` | Keep byte-identical copies instead of collapsing them |
| `--copy-sidecars` | Copy matched JSON next to organized media |
| `--skip-derivatives` | Skip recognized generated-name suffixes; off by default |
| `--verify` | Re-hash manifest targets after organization |
| `--timezone <TZ>` | Force an IANA timezone such as `America/New_York` |

`--preserve-albums` remains accepted as a deprecated alias for
`--organize date-album`. It cannot be combined with `--organize`.

## Archive limits

| Option | Default | Meaning |
| --- | --- | --- |
| `--max-file-size <SIZE>` | `50G` | Maximum actual uncompressed bytes for one entry |
| `--max-archive-size <SIZE>` | `100G` | Maximum total uncompressed bytes for one archive |
| `--max-files <N>` | `100000` | Maximum entries extracted from one archive |

Sizes accept `K`/`KB`, `M`/`MB`, `G`/`GB`, `T`/`TB`, or bare bytes. The units
are binary: `1G` is 1024^3 bytes. Whitespace and letter case are ignored. An
invalid, zero, or negative size is a usage error (exit code `2`); the program
does not fall back to a default. `--max-files` must be at least 1.

## Logging

| Option | Meaning |
| --- | --- |
| `--log-level <LEVEL>` | `error`, `warn`, `info`, `debug`, or `trace`; default `warn` |
| `-v`, `--verbose` | Phase and archive information (`info`) |
| `-vv` | Per-file diagnostics (`debug`) |
| `-vvv` | Maximum diagnostic detail (`trace`) |
| `-h`, `--help` | Print help |
| `-V`, `--version` | Print version |

Precedence is `RUST_LOG`, then `--verbose`, then `--log-level`.
Animated progress remains visible with `-v`. It is hidden at debug and trace
levels because continuous per-file log records already show activity and would
otherwise cause constant redraws.

Info and debug output can include archive paths, media filenames, temporary
paths, and GPS coordinates used for offline timezone resolution. Redact logs
before sharing them.

## Reports

When something needs attention, the tool writes:

```text
<output>/takeout-helper-report.csv
```

Columns are `phase,source,destination,detail`. The source of an extracted file
reads `<archive file>:<path inside the archive>`. Spreadsheet-leading formula
characters, including a leading tab or carriage return, are neutralized and CSV
quoting is applied.

| Phase | Meaning |
| --- | --- |
| `archive` | An archive failed to extract |
| `archive-entries-skipped` | Unsafe or oversized archive entries were skipped |
| `archive-entry-failed` | One entry was corrupt or had a name the filesystem rejects; counted as a failure |
| `orphan-sidecar` | A JSON sidecar matched no media file |
| `sidecar-ambiguous` | No single sidecar from another archive part matched this file alone; left unpaired |
| `superseded-copy` | A later run found a sidecar date and filed the file again; the source column names the older copy, which stays on disk |
| `exif-skipped-large` | An image over 512 MiB kept its contents and received a modification time only |
| `date-from-file-time` | No sidecar date; filed by the file time stored in the archive |
| `exif` | Metadata writing failed |
| `organize` | A media file could not be placed |
| `organize-warning` | Media succeeded but an album or sidecar copy did not |
| `derivative-skipped` | Excluded by `--skip-derivatives` |
| `unknown-date` | Filed under `unknown-date/` |
| `verify-failed` | A manifest target was missing or mismatched |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Completed without recorded failures |
| `1` | Completed with one or more failures; inspect summary and CSV |
| `2` | Command-line usage error reported by Clap |
| `130` | Interrupted by Ctrl+C, SIGTERM, or SIGHUP |

Warnings such as a sidecar copy failure can still leave usable media in place.
Treat a nonzero code as a reason to inspect, not as proof that nothing happened.

Run `takeout-helper-gphotos --help` for the exact reference installed on your
machine.
