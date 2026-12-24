# PaletteCraft: mechanics sheet

There is no original program to match: everything below comes from the person's request
("request") or is a design choice made while building ("estimated"). The same values are
in `mechanics.json`.

## Flow and controls

| What | Value | Source |
|---|---|---|
| Screens | 1 Palettes, 2 Painting (tabs in the top bar; the 1 and 2 keys too, when no text field, menu or dialog has the keyboard) | request: "artist creates palettes at the beginning"; keys: request: UX review, 13 December 2026 |
| First start | opens on Painting, like every start (the starter palettes are ready); with no picture the canvas shows a card with "Open picture..." and "Use sample picture", and on the first start (desktop) names the starter palette | request: UX review, 13 December 2026 |
| Open a picture | "Open picture..." file dialog, drop a file on the window, or pass a path on the command line | request |
| Close a picture | "Close" beside the picture's name (compact layout: in place of "Sample" while a picture is open); back to "No picture yet", the picture's settings stay in the recent list | request: "there is not Close the image possibility" |
| Recently opened | arrow button beside "Open picture..." lists recent pictures, newest first (file name and last two folders, "not found" if missing), each with a × that removes it and its settings (the menu stays open), then "Clear recent list"; every picture opened from a file is added | request |
| Recent list length | 10 pictures in the menu; settings kept for the last 100 pictures | estimated |
| Settings per picture | crop, view, value levels, colour levels, contour detail, lines on top, overlay (kind, grid cells, diagonals, mirroring, line colour and strength), paint type, palette (by name; first palette of that paint type if it is gone), paints per mix, lightening, mixing model, mix or glaze, Adjust for <medium> and its detail step, clicked spot; restored whenever that picture is opened again from a file. New pictures start with the current settings and no crop | request |
| Settings saved | after every finished change (no mouse button held) and when another picture is opened; "Clear recent list" forgets the settings too | estimated |
| Recent list saved | JSON next to the palettes (`PaletteCraft/recent.json`); `--screenshot` / `--self-test` never read or write it | estimated |
| Buttons, list rows, menus | react on release (tap); a press that moves more than 10 px before release is a drag, not a tap (so dragging a list on a touch screen does not press what is under the finger). Sliders and the crop frame react on press | estimated |
| Pick a colour | click or tap on the picture (Original / Greyscale / Value views) gives a recipe for a 5x5 px average; on a zoomed picture, of the spot under the pointer | estimated |
| Zoom the picture | mouse wheel over the picture: x1.18 per notch about the pointer; "+" / "-" in the bottom right corner of the picture area: x1.25; the percentage between them shows the whole picture; 100% to 800%. Along an axis where the zoomed picture still fits, it stays centred. A new picture or a crop starts at 100% | request: UX review, 13 December 2026; factors estimated |
| Move a zoomed picture | drag on it (a drag picks no spot) | request: UX review, 13 December 2026 |
| Original while held | "Hold: Original (O)" (compact layout: "Original") in the top right corner of the picture area, the O key or Space (no text field, menu or dialog open): the original picture over the study, no clicked-spot ring; not offered in the Original view unless the picture is adjusted (it then shows the picture as it was) nor in `--view` screenshots | request: UX review, 13 December 2026 |
| Select a colour level | left click on the picture or a recipe row (Colour levels and Palette mixes views) fades the other levels; the panel shows that level's recipe in place of the clicked spot's (desktop and compact), and the clicked spot's ring is hidden | estimated; desktop card: request: UX review, 13 December 2026 |
| Crop | "Crop..." then drag: outside the frame = new frame, inside = move, corner handle (12 px) = resize; "Apply crop", "Undo crop". Desktop: a bar at the bottom of the picture area with "Full" (the whole picture in the chosen shape), "Apply crop" and "Cancel" | request; bar: request: UX review, 13 December 2026 |
| Crop shapes | Free, 1:1, 4:5, 3:4, 2:3, 5:4, 4:3, 3:2, 16:9 | estimated |
| Scroll lists | mouse wheel, 1 row per notch (library: 2 rows), drag the list (one row per row height dragged), or the scroll bar beside the paint list, the colour library and the recipe list | estimated |
| Scroll bars | 3 px bar; a press up to 5 px either side of it takes it; the thumb (at least 24 px long) is dragged, a press on the bar above or below it moves a page; a press on the bar is never a click on the row beside it | request: "can't move up and down by dragging the slider, nor with the arrow keys and choose with Enter"; sizes estimated |
| Keyboard in lists | the palette list, paint list, colour library and recipe list: Up/Down a row, Page Up/Page Down a page, Home/End (Cmd+Up/Down on macOS) to the first/last row, Escape lets go. A list takes the keyboard when clicked or scrolled with the wheel; until one has, the list under the pointer does; text fields keep the arrow keys while typing. Palettes and paints: the selection moves, Enter on a palette = "Use for painting". Colour library: a cursor moves over the colours (group headers skipped), Enter adds that colour to the palette, Down in the search field goes on to the first colour. Recipes: the highlighted colour level moves, Enter turns the highlight off and on. The list follows the cursor; the cursor's row has an orange outline, shown from the first key until the next click | request: "can't move up and down by dragging the slider, nor with the arrow keys and choose with Enter" |
| Scroll panels (desktop) | the Painting screen's left panel and the Palettes screen's palette and editor columns scroll by wheel or drag when taller than the window, with a 3 px scroll bar at their right edge (as list scroll bars); the colour library keeps at least 6 rows, below that the whole editor column scrolls | request: UX review, 13 December 2026; rows estimated |
| Greyed-out buttons | a button that cannot act is drawn greyed out and ignores clicks: Crop... (no picture), Undo crop (no crop), Remove / Up / Down (no paint selected; first / last paint), Add to palette (no palette), Fewer paints... (no picture, or fewer than 2 paints), Export PDF... (no picture or palette; pointing at it says why), zoom - / + at 100% / 800% | request: UX review, 13 December 2026 |
| Pop-up explanations | shown while the pointer is over their label; match ratings, glazing layer chips and the (i) beside Method and Mixing model also open on a tap and stay open until the next press elsewhere, a second tap on them, or Escape | request: UX review, 13 December 2026 |
| Keyboard in menus | dropdowns open with their current choice highlighted; Up/Down (Page Up/Down, Home/End) move the highlight, Enter picks it, Escape closes the menu, Delete or Backspace removes a recent picture (its ×); moving the pointer over an item highlights it too | request: "can't move up and down by dragging the slider, nor with the arrow keys and choose with Enter" |
| Text fields | click to type, Backspace deletes, Enter/Escape/click elsewhere finishes; in the web build a browser input lies over the field, so phones and tablets show their keyboard | estimated |
| Tab in text fields (desktop) | Tab / Shift+Tab moves from the focused text field to the next / previous one on the screen (in the order drawn, wrapping around) and selects its text | request: UX review, 13 December 2026 |
| Delete palette | needs a second click ("Click again") | estimated |
| Palettes saved | automatically after every change, JSON in the user settings folder (`PaletteCraft/palettes.json`) | estimated |

## Picture analysis

| What | Value | Source |
|---|---|---|
| Working copy longest side | 1400 px (bigger pictures are scaled down for display and analysis; crops use the full original) | estimated |
| Views | Original, Greyscale, Value levels, Colour levels, Contours, Palette mixes: the colour levels, each in the colour its recipe mixes from the chosen palette (a level without a recipe yet keeps its own colour; greyed out with no palette); it follows palette, method and mixing changes and otherwise behaves like Colour levels | request; Palette mixes: request, 21 December 2026 |
| Value levels | default 5, range 2 to 10 | request (number chosen by artist); default estimated |
| Value banding | L* (CIE lightness) between the 0.5% and 99.5% percentiles split in equal steps; shown as evenly spaced greys black to white | estimated |
| Value scale percentages | share of the picture's area (pixels of the working copy) in each value level; they add up to 100%; caption beside the boxes, pop-up on hover | estimated |
| Greyscale | each pixel shown as neutral grey of the same L* | estimated |
| Colour levels | default 8, range 2 to 24 | request; default estimated |
| Colour reduction | k-means++ in CIE Lab, 60 000 sampled pixels, 12 iterations, fixed seed; levels sorted dark to light; shown colour = mean sRGB of its pixels | estimated |
| Contours | Canny-style edges on smoothed Lab (a*, b* weighted 0.5 against L*): Sobel gradient, thinning to ridges, hysteresis (weak edges down to 0.45 of strong), short pieces dropped | request (contours); method estimated |
| Contour detail | default 5, range 1 to 10 | estimated |
| Contour smoothing radius | ceil((11 - detail) / 2) + 1 px of the working copy, two box-blur passes | estimated |
| Contour seed share | 0.05 + 0.04 x detail of the edge ridges | estimated |
| Contour minimum length | max(6, 40 - 3 x detail) px | estimated |
| Contour line thickening | longest side / 900 px on each side (1 px for the 1400 px working copy) | estimated |
| Contours view | graphite lines (46, 46, 52) on paper (247, 244, 236) | estimated |
| Lines on top | contour lines over any other view: dark on light areas, light on dark areas | estimated |

## Adjust for the medium

One preset per paint medium, like a photo editor's preset with automatic tones: the button
"Adjust for <medium>" (Painting, left panel "ADJUST"; compact layout: the Adjust pane)
prepares the picture to paint from. The studies, recipes and PDF use the adjusted picture;
"Hold: Original" shows it as it was. Source of the feature: request, 24 December 2026
(one Lightroom-style preset per medium, without leaving the app; detail in steps). All
values below are estimated.

| What | Value | Source |
|---|---|---|
| Button | "Adjust for watercolor / acrylic / oil" toggles; it follows the chosen paint type (another medium adjusts the picture again); greyed out with no picture; (i) beside it explains it | request: 24 December 2026 |
| Detail | slider under the button while it is on and a picture is open, steps 1 (broad shapes) to 10 (all of the picture's detail); turning the button on sets the medium's own step; the picture follows when the slider is let go | request: 24 December 2026 ("at least the level of detail should be in steps"); steps estimated |
| Order | white balance, then lightness split into base / mid detail / fine detail (guided filters), tones on the base, detail added back, chroma softened, back to sRGB (out-of-gamut colours lose chroma at the same lightness and hue) | estimated |
| Values (blacks, whites) | the base lightness between its 0.5% and 99.5% percentiles is mapped onto the medium's range: watercolor L* 22 to the paper (247, 244, 236, L* 96.2); acrylic L* 16 and oil L* 10 to white paint (246, 246, 242, L* 96.8) | estimated |
| Exposure | gamma that moves the median lightness 20% of the way to the middle of the range, gamma 0.8 to 1.25 (a dark picture stays fairly dark) | estimated |
| Shadows, highlights | lift of 0.6 x shadows x 65.88 t^2 (1 - t)^5 (peak at t = 2/7), drop of the same shape mirrored for highlights (peak at 5/7); t = 0 and t = 1 stay. Watercolor 0.2 / 0.2, acrylic 0.15 / 0.15, oil 0.1 / 0.15 | estimated |
| Contrast | mid-tone S-curve, t + c (smoothstep(t) - t): watercolor 0, acrylic 0.1, oil 0.2 | estimated |
| Detail default | watercolor 4, acrylic 6, oil 7 | estimated |
| Clarity (mid detail) | lightness minus a guided-filter base (radius 2% of the long side, keeps edges of L* 10 and more; worked out on a copy shrunk until the radius is about 7 px, the fast guided filter, and applied at full size); kept 100% at step 10 down to 50% at step 1; scaled with the value range (0.5 to 1.5 x) | estimated |
| Texture (fine detail) | below step 10 a guided filter smooths L*, a* and b*: radius 1 px (step 9) to 8 px (step 1) at a 1400 px long side, keeping edges of L* 2 to 12 | estimated |
| White balance | from light near-neutral pixels (L* 60 to 97, chroma below 12; at least 2% of the picture): only the part of their average cast beyond 4 in a* or b* counts as a cast, corrected by half, at most 4; less in darker colours (black stays black). A smaller tint is taken as the colour of the light and kept; a strong cast (chroma 12 or more) is not seen as one | estimated |
| Vibrance | chroma up to 55 stays; above it softened towards 85 (tanh) | estimated |
| Dehaze | none: haze in the distance is aerial perspective a painter keeps | estimated |
| Saved | per picture (on, detail step) in the recent list; also carried to the next picture like the other settings | estimated |

## Kubelka-Munk mixing

Two-constant Kubelka-Munk. Each paint is described by its masstone colour (full
strength), its transparency and its tinting strength. With the **spectral** model (the
default) every colour becomes a reflectance curve and K and S are worked out and mixed per
wavelength band; with the **RGB** model the same equations run on the three linear RGB
channels instead.

| What | Value | Source |
|---|---|---|
| Media | Watercolor, Acrylic, Oil | request |
| Mixing model | Spectral (default) or RGB, "Mixing model" switch under "Paints per mix"; kept per picture, pictures saved before it existed get Spectral; hovering explains the two | request: "Spectral Kubelka-Munk for more accurate mixes" |
| Spectral bands | 31, from 400 to 700 nm in 10 nm steps | estimated |
| Reflectance curve of a colour | the smoothest curve between 0 and 1 with exactly that colour (least hyperbolic tangent slope squared, Newton's method); greys are flat. Every sRGB colour has one (unit test over the cube, round trip under 1 dE) | Burns 2020 (method); fit checked by unit test |
| Observer | CIE 1931 2°, multi-lobe Gaussian fit of the colour matching functions | Wyman, Sloan & Shirley 2013 |
| Illuminant | black body at 6504 K (close to D65); weights scaled so a perfect white reflector is sRGB white | estimated |
| Paper, white paint | also turned into curves (paper flat-ish, near-white) | estimated |
| Scattering S, transparent | 0.12 | estimated |
| Scattering S, half-transparent | 0.45 | estimated |
| Scattering S, opaque | 1.6 | estimated |
| Watercolor model | paint layer of thickness = pigment load over paper; K solved (per band or channel) so a full-strength layer shows the masstone | estimated |
| Paper colour | sRGB 247, 244, 236 | estimated |
| Water steps (pigment load) | 1.0, 0.75, 0.55, 0.40, 0.30, 0.22, 0.16, 0.11, 0.075, 0.05, 0.033, 0.02 | estimated |
| Water words | >=0.9 full strength, >=0.65 creamy, >=0.45 like milk, >=0.28 like coffee, >=0.15 like tea, >=0.07 light wash, else very pale wash | estimated (common painters' terms) |
| Acrylic/oil model | opaque body, R = R_inf(K/S); K = S x (1-R)^2 / 2R from the masstone | estimated |
| White for acrylic/oil | the palette's PW paint, otherwise Titanium White sRGB 246, 246, 242 opaque | estimated |
| White parts tried | 0, 1, 2, 3, 4, 6, 8, 12, 16, 24, 40 | estimated |
| Mixture | K and S added by parts x tinting strength | estimated |
| Tinting strength | 0.2 to 3.0, default 1.0 (library values per pigment) | estimated |
| Ratios tried | pairs 1..6 parts each, triples 1..4 parts each (reduced ratios only) | estimated |
| Paints per mix | default 3, choice 1 / 2 / 3 | estimated |
| Simplicity bonus | +0.8 dE per extra paint when ranking | estimated |
| Colour difference | CIE76 dE in Lab | estimated |
| Match words | <2.5 excellent, <5 good, <10 close, else rough | estimated |
| Match explanation | hovering the match label (e.g. "good  (dE 4.2)") shows a pop-up: what dE means, the four bands with this recipe's band highlighted, and that the mix is a model estimate | request |
| Recipe search budget | 12 ms per frame (rest continues next frame) | estimated |
| Fewer paints | "Fewer paints..." beside the palette strip: first the paints no recipe of the colour levels uses go (no recipe changes); then round by round each paint left is tried without: the recipes that used it are searched again, and it may go if each of those levels keeps its match word and its dE stays within the slack of the whole palette's recipe; of those that may go, the one with the least dE rise (weighted by the level's share of the picture) goes. A paint that could not go is not tried again. The white of acrylic/oil and one recipe paint always stay. "Use N paints" makes the palette "<palette> for <picture>" (or picks a palette of this paint type with just those paints) and uses it for the picture, the palette itself unchanged; "Update palette" removes the paints not needed from the palette itself | request: "the selected palette can be optimised so that it contains fewer colours without loss of mixing quality" |
| Fewer paints slack | a colour level's dE may rise by at most 1.0 (CIE76; about half the just-noticeable difference of 2.3) | estimated |
| Fewer paints budget | same 12 ms per frame as the recipe search; the whole palette's recipes come from the recipe list when it is done | estimated |

## Glazing

With the **Method** switch on *Glaze* (above *Paints per mix*, which then reads *Layers*),
each colour is built up in transparent layers instead of mixed. A layer is a Kubelka-Munk
film with its own reflectance R and transmittance T (from the paint's K and S and the
film's thickness), laid over the layer below with R' = R + T² Rg / (1 − R Rg). Two films of
one paint stack exactly like one film of the summed thickness (unit test).

| What | Value | Source |
|---|---|---|
| Method | Mix (default) or Glaze, switch "Method" in the paints panel; kept per picture, pictures saved before it existed get Mix; hovering explains it | request: "implement glazing method (layering transparent paints)" |
| First layer, watercolor | one paint as a wash on the paper, at any water step (only full strength when "Lighten first layer" is off) | estimated |
| First layer, acrylic/oil | the white ground alone, or one paint (any transparency) with the white parts tried (no white when "Lighten first layer" is off) | estimated |
| Lighten checkbox | reads "Lighten first layer" in Glaze mode: water or white only lighten the first layer; glazes always try every strength | estimated |
| Glazes | up to 2, each one transparent or half-transparent paint (never opaque paints or the white), each a different paint from the layer below it | estimated |
| Layers | the paints of all layers count against "Layers" (1 / 2 / 3, default 3); the white ground and white do not count | estimated |
| Glaze strengths tried | 1.0, 0.55, 0.30, 0.16, 0.075, 0.035 of a full-strength glaze | estimated |
| Glaze thickness, watercolor | strength x the full-strength wash (the same film as diluted paint: a first wash equals that paint diluted on the palette, unit test) | estimated |
| Glaze thickness, acrylic/oil | strength x the paint's own full-glaze thickness: the thinnest film that over the white ground lets at most 2% of the light through (T², there and back) in the band it absorbs most, or comes within 2 dE of the masstone, at most 64 K/S thickness units. So "strong" is one vivid glaze and "a veil" only tints the white, for a yellow as for a black (e.g. Ivory Black 0.14, Phthalo Blue 0.58, Hansa Yellow Light 2.6; unit test) | estimated |
| Glaze words, acrylic/oil | >=0.9 strong, >=0.45 medium, >=0.25 thin, >=0.12 very thin, >=0.06 a veil, else a faint veil | estimated |
| Glaze words, watercolor | the water words above | estimated |
| Search | every first layer x every glaze x every second glaze (exhaustive), about 1-6 ms per colour; same score as mixtures (dE + 0.8 per paint after the first) | estimated |
| Recipe text | "Cobalt Blue, then Crimson, then Lemon Yellow" (first layer up), second line the strength of each layer ("like tea / like milk / light wash"; acrylic/oil "1 paint + 3 white; glazes: thin / a veil", or "no white") | estimated |
| Accuracy | in the starter palettes glazing usually matches within dE 1-3, often closer than mixing; acrylic/oil glazing is less close where the palette lacks a suitable transparent paint (e.g. greens in Oil 1) | observed (unit-test printout, starter palettes) |
| Layer chips | small swatches right of each glazing recipe: the colour after each layer; hovering names them | estimated |
| Palette without transparent paints | Glaze gives single first layers; the switch shows "no transparent paints" | estimated |
| PDF | cover rows "Method" and "Layers", the recipe page is titled "Glazing recipes" and explains the layer order | estimated |

## Palettes

| What | Value | Source |
|---|---|---|
| Paint fields | name, pigment code (e.g. PR206), transparency, masstone colour, tinting strength | request |
| Transparency choices | Transparent, Half-transparent, Opaque | request |
| Starter palettes | Watercolor 1, Watercolor 2, Acrylic 1, Acrylic 2, Oil 1 | request (examples) |
| Watercolor 1 | Crimson PR206 (T), Cobalt Blue PB28 (HT), Yellow Deep PY35 (O), Lemon Yellow PY175, Ultramarine PB29, Burnt Sienna PBr7, Phthalo Green PG7 | request for the first three; codes and the rest estimated |
| General colour library | 45 common pigments with approximate masstone colours, brand "General", for every kind of paint; fixed (no Edit) | estimated (not measured) |
| My colour library | the artist's own colours: name, pigment(s), transparency, colour, tinting strength, brand (or own library name), for watercolor / acrylic / oil (one or more); added with "+ New colour" or "Save to my colour library" (from a palette paint), edited with Edit, deleted with Delete (asks first); saved with the palettes | request |
| New colour defaults | name "New colour", pigment "P", half-transparent, grey 128; brand = the brand filter, else the brand edited last, else "My colours"; use = the use filter, else the palette's kind of paint | estimated |
| Cancel a new colour | a colour just added ("+ New colour" or "Save to my colour library") shows Cancel (removes it again) and Save instead of Delete and Done; editing another colour or a paint, or "Add to palette", keeps it | request: "no way to cancel the new colour action" |
| Library filters | search (name, code, brand), brand (All brands, the artist's brands A to Z, General), use (All, Watercolor, Acrylic, Oil); the colour being edited always stays listed | request |
| Library grouping | Brand (default; own brands A to Z, General last), Use (Watercolor, Acrylic, Oil, then pairs such as "Watercolor + Acrylic", then "Any paint"; each colour once), None | request |
| Library and palettes | a palette paint is a library colour when name, pigment, transparency and brand agree (without case and surrounding spaces); a colour the palette has already is not added again (that paint is selected); editing the library colour changes those paints in every palette, deleting it takes them out of every palette (the dialog names the palettes); "Save to my colour library" links the paint it was saved from; paints saved without a brand (older versions) get the brand of the library colour they are an exact copy of | request: "check pigment, transparency, name and brand ... and not add it again"; "editing a colour ... should update all palettes ... or remove it from all palettes if deleted" |
| Text fields (desktop) | cursor set by click, Left/Right, Home/End (also Up/Down, Cmd+Left/Right on macOS), word jumps with Option (macOS) or Ctrl; Shift selects; select all, copy, cut, paste with Cmd (macOS) or Ctrl; Backspace/Delete; keys repeat while held; pasted line breaks become spaces; at most 60 characters. The web app uses the browser's own inputs | request: "fields do not take copy/paste nor moving with the arrows" |
| Text fields: mouse (desktop) | double click selects the word under the pointer (a run of letters and digits, of spaces, or of other signs), triple click all of the text; clicks count as one double or triple click when at most 0.5 s apart and within 10 px | request: "double click on a text field does nothing, nor does a right click open copy/paste"; time estimated |
| Text fields: menu (desktop) | right click (Ctrl+click on macOS) opens a menu at the pointer: Cut, Copy, Paste, Select all, with their shortcuts; those that cannot be used are greyed out (Cut and Copy with nothing selected, Paste with an empty clipboard, Select all in an empty field). A right click outside the selection moves the cursor there first. Keys and pointer as in other menus | request: "double click on a text field does nothing, nor does a right click open copy/paste" |
| Mixing chart | every pair at 1:1 plus 5 lighter steps per paint (water 1, 0.55, 0.3, 0.16, 0.075 or white 0, 1, 3, 8, 24 parts); pointing at a square (on touch screens: a tap) names it under the chart: the paint or the two paints, for a lighter step the water load or parts of white, and the hex colour | estimated; lighter steps named: request: UX review, 13 December 2026 |
| Colour sliders | RGB (0 to 255) or HSL (hue 0 to 360 degrees, saturation and lightness 0 to 100%), switch beside the swatch, shared by the paint editor and the editor of one's own colours; the hex field follows | request: UX review, 13 December 2026 |
| Palette strip (Painting screen) | the palette's paints as circles beside "Fewer paints..."; pointing names one; a click opens it in the paint editor on the Palettes screen | request: UX review, 13 December 2026 |

## Overlays

| What | Value | Source |
|---|---|---|
| Kinds | None, Rule of thirds, Golden ratio, Fibonacci spiral, Grid | request |
| Rule of thirds | lines at 1/3 and 2/3, rings (7 px) at the four crossings | estimated |
| Golden ratio grid | lines at 1/phi^2 = 0.382 and 1/phi = 0.618 of width and height, rings (7 px) at the four crossings | request (golden ratio grid); drawing estimated |
| Fibonacci spiral | rectangles cut at 1/phi (phi = 1.618034) of the side, 12 steps, quarter-ellipse arcs, stretched to the picture; portrait pictures start with a horizontal cut; mirror sideways / up-down | estimated |
| Grid | square cells, default 6 on the long side, range 2 to 20, optional diagonals, column letters and row numbers | estimated |
| Line colour | White, Black, Red; strength 0.15 to 1.0, default 0.8 | estimated |

## Window

| What | Value | Source |
|---|---|---|
| Window | 1400 x 880, resizable | estimated |
| Left panel / right panel | 250 px / 430 px | estimated |
| Top bar | under the app's name "Version x.y.z · About" (pointer over it: "About & updates"); a click opens the About dialog with the update check. Status messages right of the screen tabs, cut to fit; with less than 180 px free they appear at the bottom of the window instead, as in the compact layout | request: UX review, 13 December 2026; width estimated |
| Support on Ko-fi | button left of "Export PDF..." (compact layout: bottom of the Palettes pane) opens https://ko-fi.com/Q6X32AWI41 in the browser | request |
| Compact layout | below 900 px window width (phones, tablets held upright): one pane at a time, chosen in a 44 px pane bar under the top bar (Painting: Picture, Adjust, Recipes; Palettes: Palettes, Paints, Edit & library); panes taller than the window scroll by dragging or the wheel | request: "tablets and smartphones as important as desktop"; values estimated |
| Folding side panels | Painting screen, desktop layout: the picture panel (left) and the paints and recipes panel (right) fold into 32 px rails with an arrow and the panel's name; the arrow button beside each panel's heading folds it, a click or tap on a rail opens it. Below 1200 px window width both start folded; a window that crosses that width (resized, tablet turned) goes back to that default | request: fold the side panels on narrow screens, 21 December 2026; widths estimated |
| Compact Recipes pane | the mixing options (paint type, palette, method, paints per mix, lightening, mixing model) fold away behind a one-line summary and "Options v" / "Hide ^"; folded at start | request: UX review, 13 December 2026 |
| Compact Picture pane | picture buttons, the picture, the value or colour strip, then a 104 px card with the clicked spot's recipe (or the selected colour level's, in the Colour levels view); no card when the pane is less than 480 px high (phone held sideways) | estimated |
| Recipe row height | 66 px; 84 px, where the paints may take two lines, on a panel narrower than 380 px or when a recipe does not fit on one line | estimated |

## Export PDF (reference brochure)

| What | Value | Source |
|---|---|---|
| Button | "Export PDF..." at the right of the top bar; asks for the file name and folder (system save dialog), adds ".pdf" if missing | request |
| Default file name | "<picture name> - reference.pdf" | estimated |
| Page size | A4 portrait (595 x 842 pt), 42 pt margins, footer with picture name, date and page number | estimated |
| Page 1 | original picture (cropped if a crop is applied; adjusted if *Adjust for <medium>* is on, with a row "Adjusted" saying for what and the detail step) and the settings, including the mixing model | request |
| Page 2 | value levels picture with the value scale and percentages, contour drawing at the same size | request |
| Page 3 | chosen palette: paints, pigment codes, transparency, tinting strength, 1:1 mixing chart and lightening steps | request |
| Page 4+ | colour levels picture beside the Palette mixes picture (same size, captioned "PICTURE - COLOUR LEVELS" and "MIX - PALETTE MIXES") and a recipe for every level, with the chosen paints per mix (1, 2 or 3), plus the clicked spot | request |
| Match rating legend | after the recipe list: what dE means and the four match words with their dE ranges (same text as the app's pop-up) | request |
| Pictures | JPEG quality 90 at the working-copy size (up to 1400 px) | estimated |
| Text | Helvetica (built into PDF readers); letters outside its set lose their accent | estimated |

