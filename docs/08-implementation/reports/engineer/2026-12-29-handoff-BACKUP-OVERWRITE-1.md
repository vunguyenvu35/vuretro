---
id: HANDOFF-BACKUP-OVERWRITE-1-r1
status: draft
date: 2026-12-29
author-role: engineer
sources: docs/03-design/BACKUP-SYSTEM-1/tech-design.md (section 2; O1 to O10); docs/03-design/BACKUP-SYSTEM-1/screen-spec.md (3b); docs/01-business-analysis/spec/backup.md (REQ-BACKUP-09)
links: docs/04-wbs/context/BACKUP-SYSTEM-1.md
---
Role: engineer

# Handoff: BACKUP-OVERWRITE-1 (run B1 of BACKUP-SYSTEM-1), r1

- Branch: `design/BACKUP-SYSTEM-1`. Tested head `5bdca7f0`, tree `1011ce71`, with `main` 46b47544 merged in; on top of it only this report and the context note. One Mac, macOS.
- **B1 only.** B2 to B6 are not begun. No memory card goes into a backup, and nothing the person sees in the app or the CHANGELOG speaks of them; the spec and design in `docs/` do.
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. Section 3 ran on clean `git archive` extracts: the whole set at `4b782b56`, then `vuretro-library` again at `5bdca7f0`, which differs only in one test in `archive.rs`.
- Time (PRO-37): estimate 35 min, actual about 35 min, with waiting for the lock. No child agents. Context note updated: yes.
- Page build (PRO-41): none, the page did not change.

## 1. Done
| Criterion | What holds | Where |
|---|---|---|
| 09a, 09d | The backup is written to a hidden file beside the chosen place, checked, forced to the disk, and takes the name in one step. Any error before: the older one is byte for byte the same, no half file | `archive.rs` `create`, `safe_file::replace` |
| 09b | No second file possible in the folder, or the chosen file is read-only: refused, unchanged. It never writes in place | same |
| 09c | Read back through the same open file: the manifest, the number of files, each name and size, and all bytes with their check sum | `archive.rs` `check` |
| 09e | The safety copy is the same code; if it fails, nothing is restored | `service.rs`, `core/src/backup.rs` `no_safety_copy` |
| 09f | The words of screen spec 3b, whole, from the backend. "Your older backup is unchanged." only when there was one | `archive.rs` `why_not` |
| Section 2, sync | A drive that does not support the full sync gets the plain one, or none; every other error fails | `safe_file.rs` `sync` |

A leftover of a crash goes at the next backup of the same name, a day later. An older backup inside a folder that is backed up does not go into the new one, also when the folder is reached through a link.

## 2. How to check
From the root of a clean extract, touched first (`find crates src-tauri/src -name '*.rs' -exec touch {} +`), each `cargo` behind the command of process.md, "Light builds":
```sh
cargo fmt --all --check
P="-p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner"   # bash; zsh does not split it
cargo clippy --locked --all-targets $P -- -D warnings
cargo test --locked --no-fail-fast $P
cargo test --locked -p vuretro-library --lib over_an_older_one             # O1 to O6, O9, O10
cargo test --release --locked -p vuretro-library --lib -- --ignored --nocapture what_a_backup_costs
```
O7: `library/tests/backup_safety.rs` and `core/tests/service.rs`. O8: `safe_file.rs`.

## 3. Self-check results (not a PASS confirmation)
| Check | Head | Result |
|---|---|---|
| `cargo fmt --all --check` | both | clean |
| clippy `-D warnings`, core, library, play, runner | `4b782b56` | clean |
| tests of the same four crates | `4b782b56` | exit 0, none failed (library lib 938 passed, 28 ignored; core lib 131, service 249) |
| `src-tauri`: `cargo test` (debug, an empty page instead of `ui/dist`) | `4b782b56` | 63 passed |
| clippy and tests of `vuretro-library` | `5bdca7f0` | clean; exit 0, none failed (lib 938 passed, 28 ignored) |
| `src-tauri` clippy; UI tests and page build | | skipped: neither was changed |

- **Seen failing first** (`299b11f6`): 9 tests in `archive.rs`, one in `backup_safety.rs` and one in `core/tests/service.rs`. For O2 and O4 today's code first got a place where a test can step in; it changes nothing by itself. O7 failed for its words only: nothing was restored before either. In O9 only the words were new, as the TA says. O8 tests a new function, so it has no red run.
- **One assertion of mine was wrong** and was corrected after the code: it looked for "older" and found it in "folder". No expected value of an older test was changed.
- **Broken on purpose** (lost data, PRO-40): seven breaks: no check at all, content not read to its end, number of files not compared, names not compared, the older backup taken into the new one, the line about an older one always there, a failed sync accepted. Six were caught at once. The number of files was missed at first; the test got a case for it (`5bdca7f0`) and now catches it.
- **Time,** 500 MB of saves, release build, three runs each: before 7.0 to 7.3 s, now 8.2 to 8.4 s, about 1.16 times (limit: twice). Another role's builds waited for the same lock meanwhile.

## 4. Deviations and points for others
1. **`service.rs` and `core/src/backup.rs` changed too,** for the words of a failed safety copy. The archive still answers with a text, so the service knows "no room" by its first line, a shared constant. `BackupError` of B4 can replace that.
2. **A read-only chosen file** gets the message of today ("cannot create the backup file: …") and the line about the older one. The words for a folder would be wrong: another file could be made there. T11 of the spec puts both cases together: for the BA and the Designer to look at.
3. **When the safety copy fails because a save cannot be read,** the final words point to the "backups" folder, which is then not the cause. The real cause goes only to the program's log output. BACKUP-SAVES-SKIPPED-1 touches the same case.
4. The builds went through `tools/build-once.sh`, because PRO-41 came in with `main`. Before that merge: the command of PRO-40.

## 5. Not verified
- The real app and its message on the screen; a really full disk; a drive taken out; exFAT, FAT and network drives; a crash or a power cut in the middle. "No room" was a made-up error, and "sync not supported" too.
- Windows and Linux were not compiled.
- "Read back" comes mostly from the memory of the Mac, not from the drive: it finds a wrong zip, not a bad drive (limit in the design).
- Not changed, for the backlog as in section 11 of the design: a folder in `saves/` that cannot be opened is left out without a word.
