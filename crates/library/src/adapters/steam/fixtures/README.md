Steam files for the tests of `library.rs` and `vdf.rs` (STEAM-1 slice 2).

Derived from the real files recorded at gate G-1 (B0, 2026-12-22, Steam build 1797451042, under
Wine in a test prefix; domain expert report
`docs/01-business-analysis/reports/domain-expert/2026-12-22-g1-results.md`, section 2):

- `libraryfolders_before_install.vdf`: `steamapps/libraryfolders.vdf` before any install (empty `apps`).
- `libraryfolders.vdf`: the same file after installing Spacewar (480); `apps` values are `"0"`.
- `appmanifest_480.acf`: Spacewar, `StateFlags 4`.
- `appmanifest_228980.acf`: Steamworks Common Redistributables, installed with the first game.

Byte for byte as Steam wrote them (LF, tabs, doubled backslashes, no comment lines), except the
account-identifying values, which are replaced by `"0"` before the files entered the repository:
`LastOwner` (the account's 64-bit Steam ID) and `contentid`. Other games and library folders used
by the tests are built from these files in the test code.
