---
id: TEST-GFX-09-POS-10-r1
status: draft
date: 2026-12-07
author-role: tester
sources: docs/04-wbs/backlog.md (GFX-09, POS-10), src-tauri/src/front.rs, src-tauri/src/commands/launch.rs
links: DEF-005, DEF-006, DEF-007
---
# Test report — GFX-09 and POS-10 r1
- Build tested (commit): main at 3a68815 (changes of ba6119f and c6dc0fc)   Date: 2026-12-07   Environment: macOS 27.2.1, arm64, display 1512x982 points (3024x1964 Retina)

## 1. Verdict: PASS on what can be checked here (0 blocker/major defects), but the behaviour in a real window was NOT verified, so neither item may be called done until the user tries it
No agent can drive the app here, so no case in a real window was run. This is a level 1 PASS of code review plus the suite only; by process.md a PASS needs no case left unrun, so the user's try (section 5) stays open and both items stay "Awaiting the user's try".

## 2. Figures
| Group | Run | Passed | Failed |
|---|---|---|---|
| cargo fmt --check (root, src-tauri) | 2 | 2 | 0 |
| cargo clippy --all-targets -D warnings (root, src-tauri) | 2 | 2 | 0 |
| cargo test --workspace | all | all | 0 (11+1 ignored) |
| cargo test in src-tauri | all | all | 0 |
There are no automated tests of `front.rs` (it is only OS calls); none were added by the changes. CXXFLAGS was set.

## 3. Defects
- DEF-005 minor: with a zoom game, `zoom_wine_window` prompts for Accessibility at every Play; "once ever" holds only without zoom.
- DEF-006 minor: `give_frame` hands the front back after 350 ms without re-checking that the app still has it (a person who switched in that time is overridden).
- DEF-007 trivial: fixed 38 pt menu bar (33 measured), Dock and other displays ignored.
No blocker, no major.

## 4. Beyond the suite: review of the FFI, line by line
Checked and correct:
- Types: AXValue kinds 1=CGPoint, 2=CGSize; `Point`/`Size` are `repr(C)` two f64 = CGPoint/CGSize; AXError is i32; Boolean is u8; CFIndex is isize; `CGDisplayPixelsWide/High` return usize. CFString encoding 0x08000100 is UTF-8. pid is i32 (pid_t); `activateWithOptions:` takes NSUInteger (usize) and returns BOOL (u8); option 3 = ActivateAllWindows|ActivateIgnoringOtherApps. `objc_msgSend` casts match each selector (on arm64 the non-variadic cast is right).
- I read `CGDisplayPixelsWide/High` for this Mac with a small Swift program: 1512 x 982, so they are points here (the Retina assumption holds), the same as the harness's display.
- Core Foundation ownership: strings, app element, the windows list, the value from AXValueCreate and the copied position/size are each released once; the window taken from the array with `CFArrayGetValueAtIndex` is borrowed and not released (right). If position succeeds and size fails, the position is still released. A failed copy leaves null, which is skipped. The dictionary in `ask_for_accessibility` is released. No double release, no leak found.
- Null checks: front app, URL, UTF8String, running application by pid, `AXValueCreate` result. `AXUIElementCreateApplication` is not null-checked (it does not return null for a valid pid).
- Autorelease pool: pushed and popped inside each loop turn and in `give_frame`; no early exit between. Objects are not used after the pop.
- Game never appears: loop ends after 60 s and nothing happens. Game gone mid-way: `runningApplicationWithProcessIdentifier:` gives nil, which is checked; the AX calls on a dead pid return an error and are skipped. Window not yet made when `center_window` runs (3.85 s after the front): the list is empty, nothing moved, never retried (minor, noted below).
- Person in another app: at the first check nothing is done and the thread ends; before `give_frame` the game must have the front. (Hole: DEF-006.)
- Permission: without it nothing is moved and nothing crashes (early return). The file `accessibility-asked` is written before asking; if it already exists, or the write fails, or the data dir is unknown, macOS is not asked; with permission the window is moved whatever the file says. Moving the window is guarded by corner (|x|<4, y<42), fits on the screen, and the position being read; a window the person moved is not in the corner so is left alone; a window bigger than the screen (minus 38) is left to the zoom.
- Title bar: AXPosition/AXSize are of the outer frame, so the title bar counts in the height centred.
- Threads: the objc/AX calls run on a plain thread; `NSWorkspace` is used there as the older code does (reading only).
- Non-macOS: `give_frame`, `center_window`, `ask_for_accessibility` are `#[cfg(target_os = "macos")]` and only used inside `raise_wine_game` (macOS); the stub `raise_wine_game(_asked: Option<PathBuf>)` has the same signature as the macOS one, so launch.rs compiles on all systems; `Manager` is used on all platforms (`app.path()`), so no unused import. `zoom_wine_window` has a stub too. By reading, the Windows and Ubuntu CI builds are not affected; I did not compile for them (section 5).
- Zoom and centre together: a zoomed window that fills the area maps to the same position (no-op); one with a margin is moved to the middle, which is acceptable.

## 5. Not run, and why
- The real game (NFS MW 2012, DXMT): GFX-09 (title bar without switching apps) and POS-10 (window in the middle; permission dialog shown once; second start moves the window; denied permission leaves it in the corner) were NOT verified. Nobody can drive the app here, and I was told not to launch it or touch windows. The user must try it: first Play with Accessibility not granted (dialog once, window stays), grant it, second Play (window moves to the middle, title bar present), third Play without the dialog.
- Compile for Windows/Linux targets: only aarch64/x86_64 apple targets are installed. Reasoned from the cfg attributes only.
- The helper `measure/win` was run once: it printed the display (0,0,1512,982) and no game window (no game running).

## 6. Traceability
GFX-09: reviewed (take the front once, hand it back, only if the game has it; hole in DEF-006); behaviour not run. POS-10: reviewed (corner, fit, moved, once-only; hole in DEF-005); behaviour not run.

## 7. Residual risks and recommendations
- macOS 14 and later: `ignoringOtherApps` is deprecated and has no effect; an app that is not in front may not be able to take the front. In `give_frame` the app must take the front from the game (it is not the front app then), so the "take" step may be refused by the system and the title bar not appear. Only the user's try can show it; the cooperative way (`yieldActivation`/`activate(from:)`) may be needed.
- The permission is per app binary (a dev build or a new signature needs it again).
- Move the placement arithmetic to a pure function and unit-test it (DEF-007); retry the centre a few times if the window list is empty.
