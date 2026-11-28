# Ideas

Possible future features, not yet triaged or planned. Each entry says what the app does
today and what is still open for triage.

## 1. Remove a single picture from the recent list – done

A × on each row of the recent menu removes the picture and its settings (see CHANGELOG).

## 2. Export and import palettes and default settings – done

Triaged on 29 November 2026. *Export...* / *Import...* on the Palettes screen move all
palettes and the user's own colours as one JSON file; import only adds (identical ones are
skipped, a taken name gets " (2)"). Instead of a separate "default settings" control, the
app starts with the settings used last (see CHANGELOG).

## 3. Canvas (support) size and crop to its proportions – later

Triaged on 29 November 2026: waits. Simplest step when it comes back: add the missing common
ratios (A paper 1:√2, 5:7, 11:14) and a portrait/landscape swap; a size in cm only if a grid
in real units is wanted too.

Today *Crop...* offers fixed aspect ratios (Free, 1:1, 4:5, 3:4, 2:3, 5:4, 4:3, 3:2,
16:9). Proposed: enter the size of the canvas or paper (width × height, e.g. in cm), and
crop offers that ratio. The ratio can be unlocked to crop freely, independent of it.

Open for triage:
- Units (cm / inches) and whether the size is saved per picture (in the recent list).
- Whether the size is also used elsewhere: in the PDF brochure (scale, grid in cm), or for
  a grid over the picture in real units.
- Portrait/landscape: swap width and height with one tap.

## 4. Historical and well-known palettes – later

Triaged on 29 November 2026: waits. Zorn, Apelles and three primaries can be built from the
current library (Cadmium Red Light for vermilion, Titanium White for lead white, Venetian
Red for red earth); Caravaggio and Velázquez need pigments it lacks (azurite, smalt,
lead-tin yellow).

Proposed: ready-made palettes to choose from, besides the user's own, for example:
- Zorn palette (yellow ochre, vermilion / cadmium red, ivory black, white),
- Apelles' four-colour palette (white, yellow ochre, red earth, black),
- Caravaggio palette,
- Velázquez palette,
- the simplest palette of three primaries (plus white for acrylic and oil).

Open for triage:
- Which pigments each historical palette contains; sources differ, so each palette
  should state its source. Historical pigments (lead white, vermilion, smalt, ...) need
  modern equivalents from the pigment library, or new library entries.
- Whether these palettes are read-only (to be duplicated and changed), or copied into the
  user's palettes when chosen.
- For which media each one is offered.
