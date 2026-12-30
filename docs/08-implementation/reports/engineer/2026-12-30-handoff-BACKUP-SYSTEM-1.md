---
id: HANDOFF-BACKUP-SYSTEM-1-r1
status: draft
date: 2026-12-30
author-role: engineer
sources: docs/01-business-analysis/spec/backup.md; docs/03-design/BACKUP-SYSTEM-1/tech-design.md (3 to 7); docs/03-design/BACKUP-SYSTEM-1/screen-spec.md
links: docs/04-wbs/context/BACKUP-SYSTEM-1.md
---
Role: engineer

# Handoff: BACKUP-SYSTEM-1 r1 (runs B2 to B6, with BACKUP-WORDS-1)
- Branch `design/BACKUP-SYSTEM-1-B2`, `main` b0d9d536 merged in. **Tested code head `66d23777`**; after it only documents. One Mac, macOS. All runs go to `main` in one merge (tech-design 6).
- Clean handoff (PRO-34): `git status --porcelain` empty: yes. The cargo checks ran on a clean `git archive` extract of `66d23777`.
- Page build (PRO-41): key `0f973fa05e69100a`. A test that starts Vite leaves `node_modules/.vite` in the worktree, which changes the key: take the page (`get`) first, or remove that folder.
- Time (PRO-37): B4 about 20 min, B5 with the two corrections about 15 min, B6 about 5 min; B2 and B3 were not timed here. No child agents in B4 to B6. Context note updated: yes.

## 1. Where it is
| Run | What | Commits (tests; code) | Tests |
|---|---|---|---|
| B2 | cards into a backup, format, `inspect`: C1 to C7, C16 | a974f7b9; 9d5798dc, 74359e43, be3bb1d0 | `library/src/adapters/archive/cards.rs`, `core/src/backup.rs`, `core/tests/service.rs` |
| B3 | the restore of the cards: C8 to C15, C17 | ad2c073a; 71bbe262 | `archive/restore_cards.rs`, `library/tests/backup_safety.rs` |
| B4 | a game, a backup and a restore exclude one another, `BackupError`: G1 to G7 | 34366410; e89ce54b | `core/tests/data_work/service.rs` |
| S14, C5 | `place` of a card in words; a linked card folder is `link` | bc03b1b6; 56038b94 | `core/src/backup.rs`, `archive/cards.rs` |
| B5 | the page: P1 to P7, VBK | 67398919; bdf08ce1, 66d23777 (pictures) | `ui/src/lib/backupNotices.test.js`, `backupText.test.js` |
| B6 | USAGE, PC-INSTALL, TROUBLESHOOTING, CHANGELOG | with this report | none (documents) |

Red first: B4: 13 of 14 new core tests and 1 of `backup_safety` failed on behaviour (one is a guard that was green). S14, C5: 3 tests failed on behaviour. **B5 is a weak red:** both test files failed only because the modules and exports were not there yet. B2 and B3: as their commits say.

## 2. How to run
From a clean extract of the head, with a stub `ui/dist/index.html` for src-tauri. The temporary HOME is for cargo only, never for a browser.
```
export BUILD_ROLE=tester C=/Users/vunguyenvu/Projects/myapp/vuretro/.claude/cargo-target T=$(mktemp -d)
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo} RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
tools/build-once.sh run taskpolicy -c utility env HOME=$T CARGO_BUILD_JOBS=3 C=$C CARGO_TARGET_DIR=$C/root \
  CXXFLAGS="-isystem $(xcrun --show-sdk-path)/usr/include/c++/v1" bash checks.sh
```
`checks.sh`:
```
find crates src-tauri/src -name '*.rs' -exec touch {} +
P="-p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner"
cargo fmt --all --check; cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy $P --all-targets -- -D warnings; cargo test $P --no-fail-fast
export CARGO_TARGET_DIR=$C/tauri
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --no-fail-fast
```
The page, in the worktree:
```
tools/build-once.sh get
node --test ui/src/lib/{backupText,backupNotices,dataNotices,playLock,quickExit}.test.js scripts/ui-shots.backup.test.mjs
node scripts/ui-shots.mjs --out <dir> --size 1000x640 settings:data:backup-made settings:data:backup-cards settings:data:backup-question settings:data:backup-unkept settings:data:backup-busy home:backup-card home:backup-line
node scripts/ui-shots.mjs --out <dir> --size 1280x800 settings:data:backup-reload settings:data:backup-times
```

## 3. Self-check results, not a PASS confirmation
- fmt, clippy and tests of core, library, play, runner and src-tauri: exit 0. Core `service` 269, library 1036 (29 ignored), `backup_safety` 8, src-tauri 98.
- Page: 127 tests in the touched and neighbouring files passed.
- Pictures: every scenario of `ui-shots.backup.mjs` passed in its last run: at 1000 x 640 all but reload and times; at 1280 x 800 made, cards, question, unkept, Home card, reload (with the wait of 60 s) and times. Neighbours at 1000 x 640: `library:data-course`, `home:data-course`, `home:data:part`, `library:quick-exit`.
- Broken on purpose, B4, all five caught: `begin` without the look; the lock of `playing` let go too early (only G4 sees it); the set-up without the look; the place free before the play time is saved; the claim not given back. None for B5.
- Skipped: the whole `npm test` and the other scenarios (scope, CD-006).

## 4. Points for the TA
1. `RestoreFailed` has `left_out`, so `archive.rs` and `backup.rs` changed in B4 too (section 2a asks for it).
2. `finish` frees the place only after the play time is saved: a restore in between could lose its library.
3. The storage of the page has the codes `notRestored` and `kept` in place of one `cards`: T6 and T9 are closed one by one.
4. As the coordinator settled: T5 and T13 survive every reload, also that of a restore; Play of a Steam game is answered from `app.dataWork`; the names keep their line breaks.
5. A restore that stopped adds its kept cards to a T9 that is still open. `dataWork` stays after a restore until the reload.
6. Behind a link that works, a console without cards is not told; before, it was told as `away`.
7. Where the design was silent in B3: see the context note, B3.
8. Expected values changed only by the rulings of 54c0c08a: `place` and `link` in two tests of `cards.rs`. VBK-17 and 18 gave way to VBK-23 and 25, as the screen spec says. Older tests read `.text` of the new error.
9. `core_options` looks for a backup or restore only when it starts, as designed: one can still begin while a core tells its options.

## 5. Known gap, not verified
- **Gap:** after a reload of the page during a backup or restore `dataWork` is lost. The backend still refuses a Steam game, but as `busy`, and the page then says that Steam is updating the game, which is untrue. A repair needs a change of the interface.
- Not tried: the real app with a real backup, restore, reload or game; a real memory card; Windows and Linux.
- Not measured in the page: pad B on the card; the order together with F and a quick exit (unit test only); T8 from the Library and Native games (the same function; only Home was tried); `backup-busy` at 1280 x 800 after its repair; the password line, which SEC-AUDIT-1.1 brings.
- Not checked: whether flycast and pcsx2 tell their options without a game (Q-07).
- For the BA after the merge: `game-saves.md`, Limits, "Shared memory cards".

## 6. Page fix after the TA's review (tech-design 12a), branch `design/BACKUP-SYSTEM-1-C`
- **Changed:** T9 that is still open after a stopped restore outlives the next restore that works; its cards are joined with the new ones (`restored()` in `backupNotices.js`, the same way as `stopped()`). An open T6 still goes. No look, text or Rust changed.
- **Commits:** tests ce51e64e, code `bf8c9ff8` (the code head; after it only documents). Red first: 2 new tests failed on behaviour, 19 passed.
- **Self-check, not a PASS confirmation:** 85 page tests passed in the worktree (with `ui-shots.backup.test.mjs`); 79 on a clean `git archive` extract of `bf8c9ff8` (without it): `node --test ui/src/lib/{backupNotices,backupText,dataNotices,playLock,quickExit}.test.js`.
- **Page key:** `62395f220d74585e`; it replaces the key at the top for this branch.
- Two entries with the same new name would both be listed: the backend gives each kept card a free name, so the page does not look for doubles.
- Skipped: Rust (no change), pictures (no new look), the whole `npm test` (scope). Not tried: the real app.
