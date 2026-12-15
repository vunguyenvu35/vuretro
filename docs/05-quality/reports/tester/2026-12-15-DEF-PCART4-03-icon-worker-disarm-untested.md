Role: tester

# DEF-PCART4-03: the "normal exit does not cancel a newer worker" line of run_pc_icons is untested

- Item: UI-PCART steps 4 and 4a, round 2, head 067fc80 (code 8c4051c)
- Severity: minor (a microscopic race; no test gap on the panic path itself)
- Found by: mutation

## What
In `crates/core/src/service.rs`, `run_pc_icons`: the drop guard `Running` is disarmed by `guard.1 = false;` when the queue is empty. Removing that line (so the guard always sets `running = false` on drop, which could cancel a worker started between the queue release and the drop) leaves all 5 icon tests passing. No test pins the disarm.

## Reproduce
In a clean extract of 067fc80 delete the line `guard.1 = false;` and run `cargo test -p vuretro-core --test service icon`: 5 passed.

## Expected
A test that fails when a normal exit also runs the guard's reset (hard to do deterministically; a note or a backlog entry is acceptable).

## Disposition
Not blocking. Log in the backlog; no fix required for this item.
