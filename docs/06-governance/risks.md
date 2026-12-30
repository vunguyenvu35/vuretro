---
id: RISKS
status: draft
date: 2026-12-09
author-role: pm
sources: CD-003 Q4 B (the user, 2026-12-09)
links: docs/06-governance/process.md
---
Role: pm

# Risk register
Reviewed by the PM at each milestone. Likelihood and impact: low / medium / high. The user decides what to do about a risk.

| ID | Risk | Likelihood | Impact | Mitigation | Owner | Status |
|---|---|---|---|---|---|---|
| R-01 | GitHub CI is off, so a platform-specific break (Ubuntu, Windows) is not seen before a release | medium | medium | local checks on macOS only; turn CI on before a release (the user decides) | PM | open; confirmed by the user 2026-12-09 |
| R-02 | Behaviour of Windows games under Wine was checked on one machine only | medium | medium | say it in every report; ask for a second machine before a release | domain expert | open; confirmed by the user 2026-12-09 |
| R-03 | **A probe of the installer downloads and runs something. It happened on 2026-12-30**, in round 1 of WIZ-ARCHIVE-CRASH: the Tester's probe named its game "Road Rash", which matches a built-in recipe, so the app's code downloaded cnc-ddraw and the `winetricks` script and ran that script. This broke the rule "never run a downloaded program". It ran in temporary folders with a stand-in for Wine, so no Windows program ran; no process was left. Whether the script downloaded its packages too (`corefonts`, `vcrun2015`), and from where, was not checked. The Tester reported it by itself ([test r1](../05-quality/reports/tester/2026-12-30-test-WIZ-ARCHIVE-CRASH-r1.md)) | medium | medium | **Rule:** probes of the installer use a made-up name that matches no recipe or fix, stand-ins for Wine, `winetricks` and `cabextract`, and a sandbox that denies the network, tried first. Round 2 did so. Every delegation that probes the installer carries it until the skills do (PROBE-RULE-1) | PM | open; to be told to the user |
