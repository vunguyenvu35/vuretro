Role: tester

# Test report: BACKUP-OVERWRITE-1 (run B1), round 1

**Verdict: PASS for tree `3dc2093d`. 0 blocker, 0 major, 0 minor defects; four observations.**

**`main` moved during the test, so the merged tree is not tested.** `origin/main` went from 994d3d96 to `bf31ff17`. It also changes `crates/core/src/service.rs`, `crates/core/tests/service.rs`, other files of `crates/library`, `src-tauri` and `ui`. `git merge-tree` finds no conflict (merged tree `64ff1ee4`). The PM needs green checks of core, library, play, runner and src-tauri on the merged tree before a push, plus whatever the table asks for main's own `ui/` changes.

**Tested:** a clean `git archive` of head `b1981ef4`, tree `3dc2093d2291e1dd10557b7d55abde0ac4d8aba5` (code `be2c2cdc`, main 994d3d96 merged in). The worktree was clean before and after.

## Criteria
| | Result | Evidence |
|---|---|---|
| 09a older one unchanged, no half file | PASS | Errors injected after each file and at the end of the zip, 3 kinds, with and without an older backup. Two really full disks. 60 real `kill -9`: 20 left the older one whole, 40 the whole new one. The 20 hidden leftovers all had our own temporary name |
| 09b folder takes no second file; read-only file | PASS | Read-only folder (delivered test), also through a link; file mode 444; a file with the macOS "locked" flag. All refused and unchanged |
| 09c bad zip refused | PASS | Every one of the 1,108 bytes flipped and every cut length: 1,838 refused with the older one whole. All cuts were refused. The 378 accepted flips all restored exactly the same files |
| 09d takes the name in one step | PASS | Delivered test looks at the name during the work; the kill test never found a partial file. By reading, the page says "Backup saved" only after success |
| 09e safety copy | PASS | Unreadable save, read-only `backups` folder, really full disk: nothing restored, data folder the same byte for byte |
| 09f messages | PASS | Texts match screen spec 3b. An older backup is named only when there was one, and never under a failed restore |

## Checks
- run: `cargo fmt --all --check`: clean.
- run: clippy `-D warnings` on core, library, play, runner: clean. The same on src-tauri: clean.
- run: tests of core, library, play, runner: 1,655 passed, 0 failed, 36 ignored. These include core lib 131, service 250 and library lib 940, as in the handoff.
- run: src-tauri tests: 81 passed.
- run: own cases, final versions: all passed (see "Errors in my own tests").
- run: 4 deliberate breaks, all caught by the delivered tests: no read-back (2 tests failed), temporary file not removed (4), older backup put into the new one (1), restore goes on without a safety copy (2).
- run: the clean copy was rebuilt last in the shared `root` folder.
- skipped: npm tests and page build, because this item changes no `ui/` file.
- skipped: screenshots, because no page file changed. By reading, the toast shows each line of a message on its own line.
- skipped: the ignored 500 MB timing test, to keep usage low. The 1.16x figure is the Engineer's.
- skipped: full suite, not asked for.

## Own cases beyond the table
- **Full disk:** two 12 MB images in the scratchpad, HFS+ and ExFAT, both detached by me. There were 31 amounts of free room, each with and without an older backup. On each image 42 backups failed with "Not enough room for the backup" and 20 succeeded; no other message appeared. Replacing an older backup works on ExFAT.
- **Saved inside the data folder:** in `saves/`, in `config/deep/`, with a 244-byte name, through a link to the data folder, twice in a row, and with the name in another letter case. It never held itself, its temporary file or the older one.
- **Four backups at once to one name:** inside and outside `saves/`, 60 rounds each in the last run. The file was always one whole zip and nothing was left over.
- **Old and new versions:** a backup made by the code of the old main restores with the new code, and a new one restores with the old code, with the same files.
- **Link to a folder, or a link that leads nowhere:** refused, nothing changed.
- **Memory cards:** nothing in the CHANGELOG entry, the page or the guide promises them. The guide says that they are not in a backup.

## The wording for a read-only chosen file
This is point 2 in section 4 of the handoff. **Accepted.** The person sees:

`cannot create the backup file: permission denied`
`Your older backup is unchanged.`

- 09b asks only for "refused, unchanged" here, and that holds. The folder words would be untrue, because that folder does take another file.
- The text is weak: it is technical and gives no next step. I suggest the Designer writes a line such as "This file is read-only. Choose another name." This does not block the merge.

## Observations, not defects
1. When the safety copy fails because a **save** cannot be read, the message sends the person to the "backups" folder, which is not the cause. It follows the screen spec, and nothing is lost. It belongs with BACKUP-SAVES-SKIPPED-1.
2. A chosen name that is a link leading nowhere is now refused with "No such file or directory". By reading, the old code would have created the target. Rare and safe.
3. On ExFAT, macOS puts its own `._b.zip` beside the backup. It is not our temporary file.
4. When the disk is full, the zip library prints a line to the error output ("ZipWriter::drop: failed to finalize archive"). The person does not see it.

## Errors in my own tests
- The first "several at once" test failed with 7 files instead of 6. By my reading, it had left a `b.zip` in `saves/` from its first half, which the second half then rightly backed up as an ordinary file. With separate folders it passed in every later run. A separate probe of the path lookup during renames (181,239 lookups) found no wrong answer.
- The first ExFAT run failed because I had not allowed for `._b.zip`. I listed the files, allowed exactly that name, and it passed.

## Not verified
- The real app, its save dialog and the messages on screen.
- A real external drive, a drive pulled out during the work, a network drive, a power cut.
- Windows and Linux.
- A backup of many GB.
- The tree with the new `main`.

The scratch folder and disk images are removed. I changed nothing in the repository, and the real data folder was not touched. The report file is for the PM to file.
