Role: tester

# DEF-PCARTUI-01: a pixelated icon bigger than its plate is stretched and cropped (Library list thumb always; small windows)

- Item: UI-PCART step 6, branch ui-pcart-ui, head f500dcc (code 85a3793)
- Severity: major (VW-PCART-24 "never cropped" and spec 3.2 "never larger than the plate" fail on a normal screen)
- Found by: measuring the built UI (mock) in headless Chrome, 1280x800 and 1920x1080

## Steps
1. `npm run build`, open `/#library` on the mock, switch to List (the mock game "Mega Man X8" has a 64 px icon).
2. Measure `.thumb .pw .plate` and its `img`.

## Expected
Spec 3.2: 32 <= n < 96 is pixelated at `k = max(1, floor(S/n))`, "never larger than the plate". VW-PCART-24: contained, never cropped.

## Actual
Plate 28.6 x 28.6 px, img 28.6 x 64 px (width clamped by `max-width:100%`, height 64 from the inline style): the icon is squashed horizontally and the plate crops it (the screenshot shows a cut, stretched shape). Same at 1280 and 1920.

## Cause (read)
`iconRender` in `ui/src/lib/tileArt.js`: `k = max(1, floor(side*dpr/n))` gives k = 1 when the plate is smaller than the icon, so width/height = n px; `ArtPlate.svelte` `.ico img` has `max-width:100%; max-height:100%` and the `.pixel` inline size only sets both px sizes, so one side is clamped and the other is not.
It also hits Home at small windows (u = 0.5: plate 48 px, a 64 px icon) and a 80-95 px icon in a 67 px plate at 1280x800, and the Library detail (77 px) for 80-95 px icons. The unit tests do not cover side < n.

## Suggested direction (Engineer decides)
When `side*dpr < n` (k would be below 1) draw the icon smooth and contained (no pixelation), or clamp both sides; add a test with side < n.
