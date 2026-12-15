Role: tester

# DEF-PCARTUI-02: a portrait (taller than wide) icon on the smooth path overflows and is cropped by its plate

- Item: UI-PCART step 6, branch ui-pcart-ui, head dc4d9b4 (code 9ab8571)
- Severity: minor (VW-PCART-25 fails for this input, but the backend makes every icon square: `crates/library/src/tile_icon.rs` "made square again", test `a_picture_that_is_not_square_is_centred_in_a_transparent_square`, read not run here; so the case is not reachable with the real pipeline)
- Found by: measuring `ArtPlate.svelte` in a harness page in headless Chrome, dpr 1 and 2

## Steps
Mount `ArtPlate` in a plate of side P (28.6, 32, 48, 64, 66.6, 67, 77, 92.56, 96, 128 CSS px, with `side` given and measured) with a PNG icon of 40x95 or 100x256 px; measure the `img` box against the plate.

## Expected
VW-PCART-25: longer side = P +/- 1 px, aspect kept, centred, 0 px overflow.

## Actual
The `img` box is plate-wide and `width * n_h / n_w` tall (P = 67: 67 x 159.1, top aligned, so 46 px off-centre and cropped by `overflow: hidden`). Square and landscape icons (64x48, 95x40, 256x200, 256x100) are exact in all 560 cases; only portrait icons on the smooth path fail (40x95 for P < 95; 100x256 for every P). Picture: `harness_dpr2.png` in the Tester scratch (arch-shaped cut icons).

## Cause (read)
`.ico img { width:100%; height:100%; max-height:100% }` inside a `place-items: center` grid whose row is auto: the percentage height is cyclic and behaves as auto, so a portrait image keeps its aspect and is taller than the plate; landscape fits by luck.

## Suggested direction (Engineer decides)
Make the layer's grid track definite (`grid-template: 100% / 100%`) or make `img` `position:absolute; inset:0` with `object-fit: contain`. Add a portrait case to the tests.
