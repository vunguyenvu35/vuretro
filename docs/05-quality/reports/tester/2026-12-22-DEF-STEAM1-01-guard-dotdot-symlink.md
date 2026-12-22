---
id: DEF-STEAM1-01
status: draft
date: 2026-12-22
author-role: tester
sources: REQ-STEAM-08 (docs/01-business-analysis/spec/steam.md); SECURITY-PRIVACY.md section 7; tech design docs/03-design/STEAM-1/tech-design.md 4.2 "The guard" (revision 2026-12-22, D5, rules 2 and 3); crates/library/src/adapters/steam/guard.rs at a42c53a
links: STEAM-1 slice 1; TEST-STEAM-1-S1-r1 (docs/05-quality/reports/tester/2026-12-22-test-steam1-slice1.md); test plan D5
---
Role: tester

# DEF-STEAM1-01 — The credential guard lets a `..` path, a symbolic link and `localconfig.vdf` through to Steam's login files
- Severity: minor (security, defence in depth; not reachable in slice 1, see 5)   Priority (PM): P2 (proposed: must be fixed before slice 2 sends paths taken from Steam's files through the guard)
- Commit: a42c53a (code 896b038)   Environment: macOS Darwin 27.2, x86_64 toolchain, clean `git archive` extract, fake `SteamSys` (no Wine, no Steam)   Frequency: always
- Found in: r1, extra cases `x_guard_dotdot_report`, `x_guard_reader_follows_a_symlink_report`, `x_a_state_json_linked_to_a_credential_never_reaches_a_log`   Owner: Engineer   Status: new

## 1. Steps to reproduce (complete, with configuration and data)
In a throwaway extract of a42c53a, inside `crates/library/src/adapters/steam/tests.rs` (module `tests`), with `r = /d/native/steam/prefix/drive_c/Program Files (x86)/Steam`:
1. `guard::is_credential(&r.join("steamapps/../config/coplay_1.vdf"))`
2. `guard::is_credential(&r.join("steamapps/../userdata/1/7/remote/x.cfg"))`
3. `guard::is_credential(Path::new("/elsewhere/localconfig.vdf"))`
4. Make `<tmp>/Steam/config/loginusers.vdf` (sentinel text) and a symbolic link `<tmp>/state.json` pointing at it; call `guard::read_text(&<tmp>/state.json)`.
5. Adapter level: make `native/steam/state.json` a link to `<other>/Steam/config/loginusers.vdf` whose text is a JSON record; call `status()`.

## 2. Expected result (per which requirement)
REQ-STEAM-08 / SECURITY-PRIVACY 7: vuretro never opens anything under `Steam/config/`, `Steam/userdata/`, `ssfn*` or Steam's `logs/`. Tech design 4.2 (revision D5): rule 2 "a path that holds a `..` component ... is refused; the reader also refuses a path whose last component is a symbolic link"; rule 3 names `localconfig.vdf` among the refused names. 1-4 are refused (`true` / `None`); 5 reads nothing and reports `notSetUp`.

## 3. Actual result (logs, screenshots, no private data)
```
DOTDOT steamapps/../config/coplay_1.vdf refused = false
DOTDOT steamapps/../userdata/... refused = false
NAME localconfig.vdf outside userdata refused = false
SYMLINK state.json -> Steam/config/loginusers.vdf read = true
LINKED state.json status = Incomplete        (the file under Steam/config was opened and parsed)
```
`is_credential` drops `..` components (`Component::Normal` only) and matches the pair "`steam` then `config|userdata|logs`", so a `..` hop separates the pair; `read_bytes` opens with `File::open`, which follows links. The sentinel did not reach `steam.log`, `steam-setup.log` (checked), and the outside file was not deleted by Remove Steam.

## 4. Failing test / test to add
The guard cases of tech design section 10 (revision D5): refused `<root>/Config/LoginUsers.VDF`, `<root>/userdata/1/config/localconfig.vdf`, a `..` path; "a symlink named `libraryfolders.vdf` pointing at `config/loginusers.vdf` is not read"; plus an adapter case with `state.json` linked to a credential file (status `notSetUp`, nothing read).

## 5. Notes on cause (optional)
Why minor and not major: in slice 1 the guard only ever receives three fixed paths built by the app (`native/steam/state.json`, `prefix/system.reg`, the saved installer copy), and a link there needs write access to the data folder, which already gives access to the credential files. It becomes the real control in slice 2, when manifest paths (`installdir`, library folders) come from Steam's files; there it would be at least major. The Engineer's worktree already shows work on the D5 rule after the handoff (not tested here).
