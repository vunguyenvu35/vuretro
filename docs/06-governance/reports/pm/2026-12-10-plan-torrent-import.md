---
id: PM-PLAN-TOR-39
status: draft
date: 2026-12-10
author-role: pm
sources: the user's decision of 2026-12-10; docs/06-governance/process.md; docs/04-wbs/backlog.md; docs/00-overview/PLAN.md
links: docs/04-wbs/backlog.md, docs/06-governance/decisions/CD-012.md
---
Role: pm

# Plan: torrent download (TOR-39)

## 1. Intake
- Type: new feature. State: **New** (not Selected; the user sets the priority; nothing starts until then).
- Level: **2**. Reasons (process.md escalation conditions): a new dependency and a new crate; network input and untrusted files (security); it changes what the user sees and needs the user's decisions (CD-012); the criteria do not fit 1-3 sentences; it is bigger than about five days.
- Size rule: an item over about five days is split by the BA/PM. Suggested slices (the BA decides): (a) engine, queue, pause/resume, disk check, events; (b) the screen; (c) extraction; (d) handing files to the import and the installer warning.
- Scope: magnet links and `.torrent` files that the person supplies; progress, queue, pause/resume, disk-space check; files flow into the existing import and Wine install pipeline; seeding off by default; warning before running an installer that came from a download.
- Out of scope: catalogue, search, bundled sources or trackers or magnet links, seeding by default, RSS or auto-download, remote or web API.
- The rule "users import their own content; vuretro ships no ROMs, BIOS or GPTK" is kept: vuretro supplies a transport only.

## 2. Step sequence (process.md, level 2)
| # | Role | Output | Gate |
|---|---|---|---|
| 0 | User | Answers CD-012 and Selects TOR-39 | Answers recorded |
| 1 | BA (+ domain expert for the Wine install hand-over) | Spec `docs/01-business-analysis/spec/torrent-download.md`, REQ IDs and criteria, split into slices | Spec approved |
| 2a | Designer | Screen spec, mockup, measurable criteria in `docs/03-design/TOR-39/`: add (paste magnet or choose file), list with progress, pause/resume, disk-space message, first-use notice, installer warning; the user approves the new screen | Design saved and approved |
| 2b | TA | Technical design `docs/03-design/TOR-39/tech-design.md`; **ADR on the engine** (candidates: `librqbit`, libtorrent bindings; criteria: licence, platform support on macOS/Ubuntu/Windows, maintenance, size, network footprint, how upload can be switched off, how untrusted metadata is bounded); ADR for the new crate and its place in the layers (`architecture` test reads Cargo.toml); extraction readers and their licences | ADR Accepted by the user |
| 3 | Engineer | Implementation plan (TA reviews), tests first (red), then code on branch `feature/TOR-39-<slice>`, handoff report | Scoped checks green |
| 4 | Tester | Test report: engine behaviour on fakes and a local test swarm, hostile inputs (zip-slip, path traversal in torrent file names, huge declared sizes, zip/archive bombs, symlinks), disk-full, pause/resume, no upload by default; screenshots against the criteria | PASS: 0 blocker/major |
| 5 | PM | Backlog, PLAN, CHANGELOG, `docs/09-user-guide/` updated; merge after PASS; scoped checks on the merged diff | `main` green |
| 6 | PM to user | Short report with what was not verified | - |
Scoped checks will come from the decision table: a new crate means crate checks plus the `architecture` test for Cargo.toml, `cargo check` in src-tauri, UI tests and `npm run build`, ui-shots for the touched screen; the Tester names them. The full suite only when the user says "test all". Note: network tests must not need the internet in CI; a local swarm or a fake engine port is expected, the TA decides.

## 3. Open decisions for the user
Full options tables, pros and cons, and recommendations are in [CD-012](../decisions/CD-012.md). Summary (recommendation, all "opinion, no evidence"):
| # | Question | Recommendation |
|---|---|---|
| Q1 | Can the person turn seeding on (never on by default)? | B: a Settings switch, off by default |
| Q2 | Which archives unpack by themselves? | B: zip and 7z; rar and disc images are handed over as they are (the TA's ADR may move this to C if a compatible rar decoder exists) |
| Q3 | Where do downloads live? | C: the data folder by default, a chosen folder as an override |
| Q4 | Legal notice wording and place | A now (first-use notice plus the installer warning, wording from the Designer approved by the user), C (a lawyer) before a public release |
| Q5 | Visible by default? | B: hidden until a Settings switch is on |
The engine, its licence and the extraction libraries are not asked of the user: they go to the TA's ADR, which the user accepts.

## 4. Risks (to add to `docs/06-governance/risks.md` when the user selects the item)
| Risk | Impact | Mitigation |
|---|---|---|
| Legal positioning: torrents are widely used for unlicensed game copies; a "download" feature can be read as encouraging it | Reputation, store or hosting policy, legal exposure | No catalogue, search or built-in source; wording (CD-012 Q4); hidden by default (Q5); seeding off; documents say users bring their own content. Not legal advice: the PM cannot judge it, the user decides whether to ask a lawyer |
| Malware in downloads: installers and archives from strangers, run through Wine | Harm to the user's machine; Wine is not a sandbox | Downloaded files are untrusted data; warning before any installer; never run automatically; no auto-run of extracted files; extraction is bounded (size, count, depth, no path escape, no symlink follow) |
| Licence of the torrent library (and of rar/7z readers) | A GPL or non-free dependency would conflict with the project's licence and with "do not copy code from incompatible projects" | The TA's ADR checks each licence before choice; record the source in `vendor/` if vendored; the user accepts the ADR |
| Platform differences (macOS, Ubuntu, Windows): sockets and firewall prompts, NAT/UPnP, file-name rules (reserved names, case, length), disk-space API, long paths | Works on the dev Mac and breaks elsewhere (R-01: CI is off) | Platform notes in the TA design; tests on fakes for the rules; real-OS checks listed as not verified until run |
| Network exposure: a listening port, peer-supplied metadata, DHT leaking the IP | Privacy and attack surface | Upload and listening settings in the ADR; bounded metadata size; the user told in the first-use notice |
| Size: bigger than five days; unbounded disk use | Slips; full disk | Split into slices; disk check before start; the Disk space page (STO-01) lists downloads |

## 5. Not verified
- Nothing was run or tried: no engine evaluated, no licence read, no library tested on any OS.
- The TA's initial thinking (a new crate `download`, `librqbit` or libtorrent bindings, extraction of zip/rar/7z, NAT handling) is the user's idea and is neither confirmed nor rejected here.
- Legal assessment: none; this is not legal advice.
- No size estimate beyond "likely over five days" (CD-004: no estimates).
- The recommendations in CD-012 are opinion, no evidence, except where stated.

## 6. Housekeeping done
- Backlog: TOR-39 added as New, level 2; "Decisions waiting" now names CD-012.
- CD-012 written as draft; PLAN and CHANGELOG are not changed (nothing the user sees, nothing selected); nothing committed or pushed (no Tester PASS).
