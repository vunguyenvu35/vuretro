---
id: SCREEN-<ITEM>
status: draft
date: YYYY-MM-DD
author-role: designer
sources: 
links: <ITEM> (docs/04-wbs/backlog.md), the item's spec, mockup.html / mockup/*.png
---
Role: designer

# Screen spec — <ITEM> <screen name>

Saved in `docs/03-design/<ITEM>/screen-spec.md`, with the mockup (`mockup.html` + `mockup/<state>.png`) and the real-page screenshots (`real/<state>.png`, made by `node scripts/ui-shots.mjs`). The user approves it before a new screen is built.

## 1. Purpose
One or two sentences: who uses the screen and what for.

## 2. States
One row per state that gets a mockup PNG (name = file name): default, other tabs/modes, empty, loading, error, long content.

| State (file) | When | What differs |
|---|---|---|

## 3. Layout (px)
Window size the design is for (default 1280x800), regions, widths, heights, paddings, gaps, radii, font sizes. A small ASCII sketch is welcome.

## 4. Colours and tokens
Only CSS variables of `ui/src/app.css` (`--bg`, `--surface`, `--accent`, ...). Say where each is used; a new colour needs a reason.

## 5. Keyboard, focus, pointer
Tab order, arrow keys, the focus ring, what Enter/Space/Esc do, gamepad.

## 6. Empty, error and long-content cases
What shows with no data, a failure, a very long name or list, a narrow window (720 px).

## 7. How it is checked
List of checks the Tester makes by comparing the screenshot with the mockup and this spec. One line each: `L1 <state>: <what to see>`.

## 8. Known differences (mockup vs real page)
Filled after the screenshots: what differs and whether it is a defect, a mockup shortcut or an open question. Do not hide a difference.
