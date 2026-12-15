# Documentation

The folders are numbered by the life of the work, from the idea to the user. There is no `07`. Reports sit in `reports/<role>/` under the home of the role that writes them; file names stay `YYYY-MM-DD-<type>-<topic>.md`.

| Folder | What it holds | Reports of |
|---|---|---|
| [00-overview/](00-overview/) | [context](00-overview/context.md) (one page for agents) · [CHARTER](00-overview/CHARTER.md) (vision, scope) · [PLAN](00-overview/PLAN.md) (roadmap, milestones) | |
| [01-business-analysis/](01-business-analysis/) | [SRS](01-business-analysis/SRS.md) (software requirements, index of all REQ ids) · [GLOSSARY](01-business-analysis/GLOSSARY.md) (terms and domain model) · [USE-CASES](01-business-analysis/USE-CASES.md) (use case catalogue) · the plain-language specs (requirements, domain rules) in a `spec` subfolder · `templates/` (change request) | ba, domain-expert |
| [02-architecture/](02-architecture/) | [ARCHITECTURE](02-architecture/ARCHITECTURE.md) (the SAD) · [DATA-DICTIONARY](02-architecture/DATA-DICTIONARY.md) (stored files and fields) · [INTERFACE-SPEC](02-architecture/INTERFACE-SPEC.md) (commands, events, runner protocol, ports, external interfaces) · [SECURITY-PRIVACY](02-architecture/SECURITY-PRIVACY.md) (draft: threat model, network use, privacy; licences of dependencies in [THIRD-PARTY-NOTICES](../THIRD-PARTY-NOTICES.md)) · `adr/` (architecture decisions) | ta |
| [03-design/](03-design/) | [UI](03-design/UI.md) (screens) · [SCREEN-INVENTORY](03-design/SCREEN-INVENTORY.md) (every screen, dialog and overlay, flow maps) · one folder per item (screen spec, mockups, real-page shots, the TA's tech-design) · `templates/` (screen spec) | designer |
| [04-wbs/](04-wbs/) | [backlog](04-wbs/backlog.md) | |
| [05-quality/](05-quality/) | [TEST-PLAN](05-quality/TEST-PLAN.md) (draft: levels, scoped checks, environments, coverage, NFR gaps) · `templates/` (test report, defect report) | tester |
| [06-governance/](06-governance/) | [process](06-governance/process.md) · [PENDING-DECISIONS](06-governance/PENDING-DECISIONS.md) (what awaits the stakeholder; review 2026-12-21) · `decisions/` (questions for the owner, CD-NNN) · [risks](06-governance/risks.md) · `templates/` | pm, main (the coordinating session) |
| [08-implementation/](08-implementation/) | [DEVELOPMENT](08-implementation/DEVELOPMENT.md) (setup, commands) · [RELEASE](08-implementation/RELEASE.md) (release process, checklist, history) · `templates/` (implementation plan, handoff report) | engineer |
| [09-user-guide/](09-user-guide/) | [USAGE](09-user-guide/USAGE.md) · [PC-INSTALL](09-user-guide/PC-INSTALL.md) (Windows games) · [MACROS](09-user-guide/MACROS.md) · [NETPLAY](09-user-guide/NETPLAY.md) · [TROUBLESHOOTING](09-user-guide/TROUBLESHOOTING.md) | |
| [assets/](assets/) | `brand/` (logo, icons) · `images/` (screenshots, diagrams) | |
| [features/](features/) | one folder per shipped feature (user-facing notes with links to its spec, design and tests); empty so far | |
| [presentation/](presentation/) | slides, pitch and brand story; empty so far | |
| `bios/`, `rooms/` | your own files, not in git: BIOS files and ROM archives; `make check-bios` reads `docs/bios` | |

Moving documents written in the old layout (the folders work, dev, guide and the root spec folder) into this tree, and checking the links, is done by `node scripts/docs-restructure.mjs` and `node scripts/docs-linkcheck.mjs` (see the comment at the top of each).

Start with the [root instructions](../AGENT.md) if you are an agent, with [CONTRIBUTING](../CONTRIBUTING.md) if you want to contribute, and with [DEVELOPMENT](08-implementation/DEVELOPMENT.md) if you are a person.
