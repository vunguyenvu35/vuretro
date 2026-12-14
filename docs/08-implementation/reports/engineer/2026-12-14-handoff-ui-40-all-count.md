Role: engineer

# Handoff: UI-40 "All" count vs the All shelf (branch ui-40-all-count)

Result: the code already satisfies the rule; no code changed. Only a pinning test was added (`ui/src/lib/homeSystem.test.js`, last test).
Why: `systemChoices` keeps only `enabled !== false` systems with games; `visibleGames` (used by `homeShelf`) drops games of systems with `enabled === false`. Same predicate on both sides, so a disabled system is neither in the menu nor on the shelf, and "All" (sum of the listed systems' `game_count`) matches the shelf.

Commands (from `ui/`): `npm test` (520 pass, 0 fail), `npm run build` (ok).

Not verified / residual risk:
- The count is the sum of `game_count`, the shelf is `games.length`. They agree only if the backend's `game_count` equals the games listed for that system; not checked in Rust (out of scope, UI only).
- A game whose system id is missing from `overview.systems` would show on the shelf (visibleGames treats unknown as enabled) but not in the menu count. Not tested; not known to occur.
- Not checked in the running app or with the real mouse/pad scenarios.
