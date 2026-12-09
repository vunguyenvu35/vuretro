---
id: SCREEN-SET-13
status: draft
date: 2026-12-07
author-role: engineer
sources: docs/01-business-analysis/spec/settings-layout.md (SPEC-SET-13, approved); ui/src/components/Settings.svelte, ScopeBar.svelte, Backup.svelte, Storage.svelte; ui/src/app.css; the real page rendered by scripts/ui-shots.mjs
links: SET-13, DES-16 (docs/04-wbs/backlog.md); mockup.html; mockup/*.png; real/*.png
---
# Screen spec — SET-13 Settings in six tabs

Written after SET-13 was built (the first use of the design gate, DES-16), so it describes the page the spec asks for and records where the built page differs (section 8). Mockup: `mockup.html` rendered to `mockup/<tab>.png`; real page: `real/<tab>.png`, both 1280 x 800, regenerate with the commands in section 7.

## 1. Purpose
The Settings page is where a person sets how games look, play and sound (Display, Gameplay, Sound: with an "Applies to" scope), manages the data of vuretro (Data: backup, restore, export, disk space), reads the shortcuts (Shortcuts) and finds About and Support (Help). Each kind of thing has one tab; none is long without need.

## 2. States
| State (file) | When | What differs |
|---|---|---|
| `display` | the default and the first tab | scope bar, 320 px preview, 8 rows (window size 1x-6x, smooth motion, full screen, whole-number scaling, smooth when enlarged, CRT, LCD, Scale2x), "Reset Display to defaults" |
| `gameplay` | tab 2 | scope bar, 7 rows (pause on blur, rewind, fast-forward speed, sound while fast-forwarding, carry on, insert a coin, vibration), reset |
| `sound` | tab 3 | scope bar, 2 rows (game sound, volume), reset |
| `data` | tab 4 | no scope bar, no Saved pill, no reset; blocks "Backup and export" and "Disk space" |
| `shortcuts` | tab 5 | three read-only lists, no scope bar |
| `help` | tab 6 | two rows: About, Support |
| `data-system-scope` (real only) | a system is chosen in "Applies to" on Gameplay, then Data is opened | must look exactly like `data` (REQ-SET-16) |

Not drawn (the Tester checks them on the real page): a system or game chosen in the scope bar (the editor replaces the rows), Saved pill visible for 1.8 s after a change, the disk list while measuring, the 720 px window.

## 3. Layout (px), window 1280 x 800
- Sidebar 224 wide (unchanged). Page = the rest (1056). Page padding 32 left and right; content column max 860, centred (x 322 to 1182 at this size).
- Top block (does not scroll): padding-top 40; heading "Settings" 28 px / weight 600 (Space Grotesk); subtitle 14 px muted, 8 below the heading; "Saved" pill top right of the column (13 px, radius 999, padding 6 x 12).
- Tab strip: 22 below the subtitle; 1 px bottom border `--border`; each tab padding 10 16 12, 14 px weight 600; gap 2; **a 22 px extra gap before Data** separates game tabs (left) from app tabs (right). Chosen tab: accent text and a 2 px accent bar (inset 10 each side, on the border line). Strip height about 40.
- Scroller (scrolls; the strip stays): padding 0 32 64; panel area starts 22 below the strip.
- Scope bar: 10 14 padding, radius 12, `--surface` with 1 px `--border`, label "APPLIES TO" 12 px uppercase, select min 230 wide, 36 high, hint 12 px `--faint`; 20 below.
- Card: `--surface`, 1 px `--border`, radius 16, shadow 0 12 32 rgba(0,0,0,.25). Row: padding 18 22, gap 16, 1 px divider; icon tile 36 x 36 radius 10; title 14 px 600; description 13 px muted, line height 1.45; control on the right (switch 52 x 28; segmented control: 6 padding, radius 12; buttons 36 high, radius 8).
- Display preview: 320 high, monitor with 10 px bezel, size label pill under it.
- Group heading (Data, Shortcuts): 12 px uppercase, letter spacing .1em, muted, 36 above (0 for the first), 10 below.
- Reset link: right aligned under the card, 16 above, 13 px muted, dashed underline.
- Height budget at 1280 x 800: scroller viewport = 628 (800 - 172 top block).

```
 Settings                                                  [v Saved]
 Choose how games look. Applies the next time you start a game.
 (Display)  Gameplay  Sound   |  Data  Shortcuts  Help      <- strip, fixed
 ------------------------------------------------------------
 APPLIES TO [ All games v ]  hint                            <- scroller
 +----------------------------------------------------------+
 |  preview 320 px                                          |
 |  [icon] Window size ........................ [1x..6x]    |
 |  [icon] Smooth motion ............................ (o)   |
 +----------------------------------------------------------+
                                  Reset Display to defaults
```

## 4. Colours and tokens
`--bg` page, `--surface` cards and scope bar, `--surface-2` buttons and tracks, `--border` dividers and outlines, `--text` titles, `--muted` descriptions, inactive tabs and group headings, `--faint` the scope hint, `--accent` chosen tab, primary buttons, switches on, chosen segment, focus ring, `--ok` the Saved pill, `--brand-magenta` the picture-look tiles. No new colour. Fonts: `--font-body` (Inter), `--font-head` (Space Grotesk) for the heading, `--font-mono` for sizes and keys.

## 5. Keyboard, focus, pointer
- The strip is a `tablist`; only the chosen tab is in the Tab order. Left/Right move the focus with wrap-around, Home/End to the ends; the focus alone does not open a tab; Enter or Space chooses it. Focus ring: 2 px accent, inset.
- Choosing a tab: the content goes to its top, the focus stays on the tab.
- Shortcuts panel is focusable (it holds no controls) so the keyboard can scroll it.
- Gamepad: D-pad left/right along the strip, down into the tab, A presses.
- Opening Settings (tile or Cmd/Ctrl+,) shows the remembered tab (`vuretro.settingsTab`).

## 6. Empty, error and long-content cases
- Game tabs wait for the settings to load; Data, Shortcuts and Help do not wait (REQ-SET-16).
- Data: the disk list grows with the user's data and is the only content allowed to grow; a failed measurement shows the Storage block's own message (unchanged).
- Long game or system names in the scope select are cut with an ellipsis inside the 230+ px control (Select component).
- 720 px wide window: the strip scrolls sideways without a scrollbar and the focused tab scrolls into view; the content column shrinks (REQ-SET-06). Not drawn; to be checked with `--size 720x800`.

## 7. How it is checked
Make the screenshots (`npm run build` first): `node scripts/ui-shots.mjs --item SET-13` and `node scripts/ui-shots.mjs --item SET-13 mockup:docs/03-design/SET-13/mockup.html`. The script prints, per tab, whether the content scrolls at the window size. Compare `real/<tab>.png` with `mockup/<tab>.png`:
- L1 display: strip with six tabs, a visible gap before Data, Display chosen (accent text and bar); scope bar; 320 px preview; Window size row; reset link at the end.
- L2 gameplay / sound: same header and strip with the chosen tab moved; scope bar; rows as listed in section 2; reset link named after the tab.
- L3 data: no scope bar, no Saved pill, no reset; "Backup and export" with three rows; "Disk space" with the total and the list.
- L4 shortcuts: no scope bar; three lists in two columns; list titles as headings.
- L5 help: two rows; About is a normal button, Support is the accent button.
- L6 data-system-scope: identical to L3 (nothing of the chosen system shows).
- L7 fit at 1280 x 800 (REQ-SET-04): Sound, Help and the Backup block of Data fit; Gameplay fits (see 8.1); Display and Shortcuts at most two screens (see 8.1). Use the "scrolls" line the script prints.
- L8 no clipping, no overlap, text readable, spacing as in section 3.
- Still needs a person on the running app: sticky strip while scrolling (REQ-SET-05), 720 px (REQ-SET-06), focus after choosing (REQ-SET-21), the menu entries (REQ-SET-14/15).

## 8. Known differences (mockup vs real page)
Read from the PNGs on 2026-12-07 (Chrome headless, mock backend, 1280 x 800). The real page is the standard for wording and the mockup is a layout mock, so wording shortcuts are not listed.

Differences that matter (candidates for a SET-13 follow-up; not fixed here):
1. **REQ-SET-04 is not met on Gameplay, Display and Shortcuts at 1280 x 800.** Measured content height in a 628 px scroller: Display 1504 (2.4 screens, the spec allows at most 2), Gameplay 966 (1.5 screens, the spec says it fits), Shortcuts 1440 (2.3 screens, at most 2). Sound (628) and Help (628) fit; the Backup block of Data fits (it ends at y 540), the whole Data tab is 799 and grows with the list. The mockup shows the same row sizes, so it does not meet REQ-SET-04 either: with 7 rows of about 98 px plus the 118 px scope bar, Gameplay cannot fit 628 px without making rows denser. This is a gap between the spec's criterion and its own design: it needs the PM or user (denser rows, or relax REQ-SET-04 for Gameplay).
2. **Fast-forward speed: the chosen "4x" does not look chosen.** On the real Gameplay tab the 4x segment (the default) is drawn dim with no accent pill, while the chosen "2x" of Window size on Display has one. Not diagnosed (it could be a transient state or a missing style); the Tester should check it on the running app. The mockup draws it chosen.
3. **"Applies to" select is full width in the real page** (about 830 px) with the hint on its own line below; the mockup has it at 230 px with the hint under. Real looks fine; the mockup is the one to correct.

Differences that are mockup shortcuts:
4. The mockup sidebar is simplified (no icons, fewer systems, no search, no footer hint); it is unchanged by SET-13.
5. The mockup shows the "Saved" pill on the game tabs; the real pill is invisible until a change is saved (the right behaviour; the mockup shows the visible state).
6. The preview picture is a gradient in the mockup and a mock game picture in the real page; the real heading sits about 6 px lower (line height).
7. The mockup holds fewer and shorter descriptions and shorter shortcut lists; the real rows wrap to two or three lines, which makes them taller (this is what drives item 1).

Not compared (below the first screen, the screenshots are the viewport only): the lower rows of Display, Gameplay, Shortcuts and the disk list.
