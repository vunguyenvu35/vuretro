---
id: TEST-STEAM-1-S1-r2
status: draft
date: 2026-12-22
author-role: tester
sources: >
  handoff r2 docs/08-implementation/reports/engineer/2026-12-22-handoff-steam1-slice1-r2.md (head 30d738e, code 8898cfa);
  tech design docs/03-design/STEAM-1/tech-design.md "Revision 2026-12-22" (main checkout); screen spec docs/03-design/STEAM-1/screen-spec.md;
  TA conformance review (must-fix 1-6, should-fix 1-7, as listed in the handoff); round 1 docs/05-quality/reports/tester/2026-12-22-test-steam1-slice1.md and DEF-STEAM1-01..04
links: STEAM-1; CD-029 (merge after G-1 items 1-2); DEF-STEAM1-01..04
---
Role: tester

# Test report — STEAM-1 slice 1 (Setup + Open Steam) r2
- Build tested: 30d738e (code 8898cfa; on top of a42c53a: f9ee9ff red, 1575244 code, 5e33009 red, 8898cfa DEF-02 fix), as a clean `git archive` extract (`steam-tests/out/x-30d738e`). My extra cases ran in a second extract (`out/x-extra2`). The worktree was not touched.
- Date: 2026-12-22. Environment: macOS Darwin 27.2, x86_64 toolchain, my own cargo target folders (CD-031), headless Chrome, Node 23. There was no Wine, no Steam, no Valve download and no real app run.
- Intake (PRO-34): `start.sh` confirmed the worktree was clean and that HEAD was 30d738e before the extract was made.

## 1. Verdict: PASS (for 30d738e, for everything that can be tested without a real Steam)
- Defects DEF-STEAM1-01..04 are fixed and re-tested.
- The design revision (D1, D3, D5, the dialog listening to `steam-state`) and TA must-fix 1-2 behave as specified. There are three exceptions, all minor and covered in 4.3: the Engineer's declared deviation for the `prefix` step, and two worst-case overshoots of the "≤ 2 s in a Wine step" bound.
- This round found no new defect.
- Merge still waits for G-1 items 1-2 (CD-029).

## 2. Figures: run / passed / failed / skipped
| Check | Result |
|---|---|
| `cargo fmt --all --check` and the same in src-tauri | run: clean |
| `cargo clippy -p vuretro-core -p vuretro-library -p vuretro-play -p vuretro-runner --all-targets -- -D warnings` | run: clean |
| `cargo test -p vuretro-core -p vuretro-library` | run: all pass. Core 95 (+1 ignored), architecture 4, service 124, library 545 (+13 ignored), doc-tests ok. These match the handoff |
| `cargo test -p vuretro-play -p vuretro-runner` (direct dependents of core) | run: 107 pass, 72 pass (+1 ignored) |
| src-tauri clippy, and `cargo test --manifest-path src-tauri/Cargo.toml` (`commands/steam.rs` changed) | run: clean; 16 pass |
| `node --test` on the touched UI tests and every test that imports a touched module (the same 12 files as r1, which include `scripts/ui-shots.test.mjs`) | run: 219 pass, 0 fail |
| `npm run build` | run: ok, no warning |
| ui-shots: the 10 STEAM-1 scenarios at 1280x800, 720x800 and 1000x640 | run: 30/30 ok. The scenarios now also check the step colours (DEF-02) |
| ui-shots regressions: `settings:data`, `sidebar:expanded`, `sidebar:rail`, `sidebar:expanded-narrow`, `library:menu:normal`, `home:open`, `library:quick-exit:steam` | run: 7/7 ok |
| Static audit, compared with r1 | run: only one new hit, `ServerKill` in `setup.rs:82`, which is the cancel path the revision requires. Two directory listings (`read_dir`) in `remove.rs`, not file reads |
| Not run under CD-006 (no "test all" was asked): `cargo test --workspace`, the whole `npm test`, other ui-shots scenarios | skipped: out of scope |

**Page probes (r1 probes re-run on the r2 build):**
- `probe-s1.mjs`: 146 checks. The same 13 FAIL and 7 for-judgement rows as r1. They are the old VST-3 wording and the 12 faults of my own harness, all re-measured by `probe-s1b.mjs`.
- `probe-s1b.mjs`: 69/69 pass.
- `probe-s1c.mjs`: 3/3 pass. VST-20 and VST-25 now pass; they failed in r1.
- `probe-s1d.mjs`: 5/5 pass.
- UI-store harness (the real `steam.svelte.js` compiled by Svelte): 14/14 pass. These are the r1 cases plus the two `steam-state` listener cases.

**Extra Rust cases:** my r1 cases were ported to the new signatures and new ones added: 12 adapter tests, all pass. Their measured behaviour is reported in section 4.

**Mutation checks:** 10 mutants, judged against the Engineer's tests only.
- 8 were killed: guard `..`, guard root prefix, `state.json` first, Stop in a Wine step, Remove of an unfinished folder, installer chunk stop, the core quit let-go, and the UI `phaseOnState`.
- 1 survived but changes nothing: the reader's `is_symlink` test is also covered by its `is_file` test.
- 1 was not applicable: the `localconfig.vdf` mutant did not compile because the array size is fixed. My rule-table case covers that name.

## 3. Defects
| ID | Severity | r2 status | Re-test |
|---|---|---|---|
| DEF-STEAM1-01 | minor (security) | fixed, re-tested, closed | `..` paths, `localconfig.vdf` anywhere, a relative path, and a link in the last component are all refused. A `state.json` that is a link to `Steam/config/loginusers.vdf` is not read: status `incomplete`, setup `other`, Remove refused, the outside file kept, and no sentinel in either log |
| DEF-STEAM1-02 | minor (visual) | fixed, re-tested, closed | The current and failed labels are `--text` 600 (VST-20, VST-25 pass). ui-shots now checks this, and the failed screenshot matches the mockup by eye |
| DEF-STEAM1-03 | minor | fixed, re-tested, closed | The data folder under `/x/Steam/config/…` or `/x/Steam/logs/…`, a game's `config/` and `logs/` folders, and a game folder named `Steam` are all allowed |
| DEF-STEAM1-04 | trivial | fixed, re-tested, closed | `make_prefix_at` sits above `make_prefix`'s doc comment, and each function has its own |

There are no new defects. The out-of-scope `App.svelte` ReferenceError `onPreparing` from r1 is still in this build: it shows in the probe console. The stakeholder has asked for it to be fixed as APP-IMPORTS-1. It is not part of this item.

## 4. Revision and must-fix items, extra cases
### 4.1 D1 Stop (run on the real code paths where possible)
- **Installer download:** I ran the real `read_capped` with a slow body. Stop at 200 ms gave `cancelled` 4 ms later. The bound is ≤ 1 s.
- **Engine download:** the Engineer's `copy_checked` test shows no chunk is read after the one in progress when Stop is pressed, and no partial file is left. Callers that pass no flag are unchanged, which I checked by reading the code and through that test.
- **Unpacking:** Stop kills the `tar` child, which is polled every 100 ms. The Engineer's test with a real `sleep` child ends in under 2 s, and `fetch_sikarugir` deletes the work folder as before.
- **Wine step:** I ran the real `RealSys::run` with a real `/bin/sleep 30` child and Stop at 300 ms. It answered `cancelled` 2.16 s after Stop. The stand-in for `wineserver -k` kills nothing, so the child was killed after the 2 s wait (see 4.3).
- **Adapter level:**
  - Stop during the engine download: `cancelled`, no `-k` sent, `state.json` `done: []`.
  - Stop during the installer download: `cancelled`, no Wine call, marks up to `windows10` kept.
  - Stop during `winecfg` or the installer: `server -k` sent, `cancelled`, marks kept.
  - A stop is never reported as `engineDownload` or `installerDownload`.
- The page still closes the dialog at once and shows T9 (`probe-s1d`, harness).

### 4.2 D3, must-fix 2, D5, the dialog listener and must-fix 1
- **D3:**
  - A setup refused at `space` leaves no `native/steam/`.
  - A failure at `engine`, `windows10`, `download`, `install` or `firstStart` leaves `state.json`, and Remove Steam then succeeds.
  - An empty folder, or one holding only `state.json.tmp`: status `notSetUp`, setup goes on, Remove succeeds.
  - A folder with other content: setup `other`, Remove refused, content byte-identical.
- **Must-fix 2:** a `state.json` that is empty, not JSON, a directory, version 2 with another shape, or v1 with a bad shape gives status `incomplete`, setup `other`, and the file is unchanged. A v1 file with unknown fields is accepted.
- **D5:** the whole table of tech design section 10 gives the right answer: every refused case refused and every allowed case allowed, including `config/htmlcache/Cookies` refused under the root. A path compares component by component, so `.../Steamapps/config/x` is not "under" `.../Steam`.
- **Dialog listener:** `steam-state` `ready` moves "Sign in to Steam" to "Steam is ready", and the dialog's other states are left alone (the store harness and the Engineer's test agree).
- **Must-fix 1, quit:**
  - The Engineer's test checks the sum: 3 + 10 + 15 + 2 + 5 = 35 s. It also checks each step's bound with short timings; this is a short-timing check, not a simulated clock.
  - I ran the default bounds with a Steam that never ends. The adapter shutdown took 15.00 s (Steam's 15 s wait; the fake's hand-off and server calls return at once). The limits were passed as 10 s, 2 s and 5 s, in the order `-shutdown`, `-k`, `-w`.
  - The core's 3 s let-go is checked by the service test and was killed by mutation.
  - The real time spent probing processes is not in the 35 s budget (see section 5).
- **Other:** only `WINEPREFIX=` of each process environment is kept (`only_prefix` drops `TOKEN=…` and `WINEPREFIX_X=`). The probe still matches only this prefix (r1 cases re-run). Installer cap and hash cases are unchanged from r1.

### 4.3 Engineer-declared deviations, my judgement
- **The `prefix` step cannot be cut midway.** The flag is checked when the step returns. This is a departure from the revision's "≤ 2 s in a Wine step" for `prefix`, and it only matters while the engine's shared template is first built (about a minute, once per engine). The dialog still closes at once with T9; until the step ends, a new setup gets `busy` (T4). I judge it minor and acceptable, but the tech design must record it. TA: amend 3.1 or ask for it to be done.
- **Unpacking is stopped by killing `tar`.** The outcome is the same (≤ 1 s, work folder deleted); only the `tar` output is lost from the setup log on that path. Accepted.
- **INTERFACE-SPEC 2.8 wording is stale** ("stops at the next step boundary"). This is a documentation task for the TA; the contract does not change. Accepted.
- **Two worst-case overshoots I measured; they are findings, not defects:**
  - A child that survives `wineserver -k` is killed after the 2 s wait, which makes 2.16 s instead of 2 s.
  - If `wineserver -k` itself hangs, its own 2 s limit comes first, so the worst case is about 4 s.
  - In the normal case `-k` ends the step at once.
  - A stalled HTTP read is cut only by the 60 s receive timeout (declared by the Engineer).

### 4.4 Residual points for slice 2 / the TA (within the letter of the D5 rule)
- A link in a middle component is followed. The rule covers only the last component, and my case read a file through a linked middle folder.
- The prefix's `dosdevices/c:/Program Files (x86)/Steam/config/…` is another path into the Steam root. It is not "under" the root component by component, so it is allowed.
- Neither can be reached in slice 1, where only fixed paths are read. Slice 2 should map Windows paths only through `drive_c` and resolve links before the check.
- An engine deleted while the `engine` mark stays makes every setup end with `engineDownload`, because a done mark is never fetched again. The same was true in r1. This is an observation for the backlog, not part of the revision.
- An interrupted copy of the shared template keeps the `system.reg` shortcut in `make_prefix`. This is existing shared logic and not changed here.

## 5. Not run, and why
- **Real Steam, Wine, CDN and engine download.** Not allowed and no account. This leaves:
  - G-1 item 1: sign-in in Steam's own window on this Sikarugir Windows 10 sandboxed prefix.
  - G-1 item 2: Steam's library page draws after sign-in.
  - The real `wineserver -k` ending a Wine step within 2 s.
  - Stop during the real 219 MB download.
  - Whether `OnlyIfNotSet` environment reads and the kept `System` see `WINEPREFIX` of Sikarugir processes, and the probe time.
  - Real process names, the first start within 300 s, the Windows 10 `ProductName`, and whether the installer pin still matches Valve's file.
  - R-4: Cmd+Q quit within 35 s with nothing left, including the real time spent probing processes.
  - R-5: the space freed by Remove.
  - Steam's stdout in `steam.log` (credential sentinel).
- **The real Tauri app:** the `ExitRequested` hook, the supervisor waker on real events, toasts.
- **Windows and Linux builds, and other Macs.**

## 6. Traceability (changes since r1)
- REQ-STEAM-07 (retry/Stop): now covered by D1/D3 runs.
- REQ-STEAM-08 (credentials): the guard rule table, the link and `..` cases, environment trimming.
- REQ-STEAM-25 (Remove): unfinished and foreign folders.
- REQ-STEAM-26 (quit): bounds, let-go, hung Steam.
- Tech design 4.4: the dialog moves from sign-in to ready.
- The rest is as in r1, section 6.

## 7. Residual risks and recommendations
- Before merge: G-1 items 1-2 (CD-029).
- TA: record the `prefix`-step deviation and the worst-case Stop bounds in 3.1, update INTERFACE-SPEC 2.8, and carry 4.4 into slice 2's guard use.
- Scratch evidence (not in the repo), in `/private/tmp/claude-501/s/037950122213/scratchpad/steam-tests/`:
  - logs and screenshots: `out/rust-30d738e.log`, `out/r2/` (probe logs, `shots-b/`, `shots-ui/`, static audit);
  - extra tests: `tester_extra_r2.rs`;
  - UI-store harness: `steam-store-harness-r2.mjs`.
