# Changelog

What changed in each version of PaletteCraft (called Painting Colour Assistant up to
version 0.3.2). The newest version is at the top.

## 0.11.0 – 24 December 2026

- **Adjust the picture for your medium.** *Adjust for watercolor* (or acrylic, or oil), a
  new button under *Crop* (on phones under *Adjust*), prepares the picture to paint from,
  like a photo editor's preset with automatic tones. The picture's darkest and lightest
  values move into the range the medium paints. In watercolor that is the white paper down to
  the deepest wash; oil reaches darker than acrylic. Shadows are opened, highlights held,
  part of a colour cast taken away (the colour of the light stays) and colours no paint
  reaches softened. A *Detail* slider simplifies the picture in 10 steps, from broad shapes
  to all of its detail; each medium starts on its own step. The value and colour studies,
  recipes and PDF use the adjusted picture, and *Hold: Original* shows the picture as it
  was, now also in the *Original* view. Each picture remembers the setting.

## 0.10.1 – 22 December 2026

- **Fewer paints: update the palette itself.** Besides *Use N paints*, which makes a new
  palette of the paints found, the *Fewer paints...* dialog now has *Update palette*: it
  removes the paints not needed from the palette you started from, so no extra palette
  is made. The palette changes for every picture that uses it.

## 0.10.0 – 21 December 2026

- **Palette mixes view.** A new view shows the picture's colour levels each in the colour
  its recipe mixes from the chosen palette, so you see how the picture looks painted with
  those paints. Click a level as in *Colour levels*. The PDF brochure shows it beside the
  colour levels on its recipe page. *Lines on top* is now called *Contour lines on top*
  and has a row of its own.
- **Same lettering everywhere.** The desktop app now always uses the DejaVu Sans font it
  carries, as the web app does. Before, it used Arial or Segoe UI, and on Linux systems
  without DejaVu Sans in the expected folder (Fedora, for one) a small pixel font.
  Labels that were cut short in it now fit: the Fibonacci spiral's mirror buttons read
  *Mirror: Sideways / Up/down*, and the mixing options leave room for *Paints per mix*.
- **Fold the side panels away.** On the Painting screen the picture panel (left) and the
  paints and recipes panel (right) fold into narrow rails with the arrow beside their
  heading, so the picture gets the room; a click or tap on a rail opens the panel again.
  On windows narrower than 1200 px (small laptops, tablets and phones held sideways) both
  start folded.
- **Zoom and move the picture.** The mouse wheel zooms the picture about the pointer (up
  to 800%), and so do *+* and *-* in the bottom right corner of the picture area; the
  percentage between them shows the whole picture again. Drag a zoomed picture to move it.
  A click still gives the recipe of the spot under the pointer.
- **Compare with the original.** Hold *Hold: Original* in the top right corner of the
  picture (or the O key or Space) to see the original picture over a study; let go to go
  back.
- **Colour levels on the desktop.** In the *Colour levels* view, a click on the picture now
  shows the recipe of that colour level where the clicked spot's recipe was, as on phones;
  the ring of the clicked spot is hidden in that view.
- **Crop bar on the picture.** While cropping on the desktop, *Full*, *Apply crop* and
  *Cancel* float at the bottom of the picture, where you are looking.
- **Starts on the Painting screen**, the first time too. With no picture open, the middle
  of the window offers *Open picture...* and *Use sample picture* (or drop a file there);
  the first time, the desktop app also names the starter palette. In the browser, also on
  iPhone and iPad, that *Open picture...* opens the file chooser at once.
- **Panels scroll on short windows.** On the desktop, the left panel of the Painting screen
  and the palette and editor columns of the Palettes screen scroll (wheel, drag, or the
  scroll bar at their edge) when they are taller than the window, so no control is out of
  reach; the colour library keeps at least 6 rows.
- **Greyed-out buttons.** Buttons that cannot do anything at the moment are greyed out
  instead of doing nothing: *Crop...* without a picture, *Undo crop* without a crop,
  *Remove*, *Up* and *Down* without a selected paint or at the ends of the list, *Add to
  palette* without a palette, *Fewer paints...* without a picture or with fewer than 2
  paints, *Export PDF...* (which says why when you point at it) and the zoom buttons at
  their limits.
- **Tap for explanations.** A tap on a match rating or on the layer chips of a glazing
  recipe keeps its explanation open until the next tap elsewhere, so it works on touch
  screens too; a small *(i)* beside *Method* and *Mixing model* does the same.
- **More room for recipes on phones.** On the *Recipes* pane, the mixing options fold
  away behind a one-line summary (palette, method, paints per mix, mixing model) and an
  *Options* button.
- **HSL sliders.** The colour of a paint or of your own colour can be set with hue,
  saturation and lightness sliders as well as red, green and blue (*RGB* / *HSL* switch
  beside the swatch).
- **Keyboard.** Tab and Shift+Tab move between text fields and select their text. The 1 and
  2 keys switch to the Palettes and the Painting screen when you are not typing.
- **Palette strip.** On the Painting screen, a click on a paint beside the palette opens it
  for editing on the Palettes screen.
- **Mixing chart.** Pointing at a lighter step (*with water* / *with white*) names the paint
  and how much water or white it has; every square also shows its colour as hex.
- **Top bar.** *Version 0.10.0 · About* under the app's name shows where the update check
  is. A status message too long for the top bar appears at the bottom of the window
  instead of running over the buttons.
- **Zooming the web page.** In the web app, after the browser's zoom is changed, text
  fields and *Open picture...* again react where they are drawn; until now that needed a
  reload of the page.

## 0.9.0 – 12 December 2026

- **Fewer paints.** Recipes seldom use every paint of the palette. *Fewer paints...* beside
  the palette on the Painting screen finds the fewest of its paints that mix the picture's
  colour levels as well as all of them: no colour level gets a worse match rating, and none
  a colour difference more than dE 1 higher. It lists the paints to keep and those not
  needed; *Use N paints* makes a palette of them (named after the palette and the picture,
  for example *"Watercolor 1 for Harbour"*) and uses it for this picture. The palette you
  started from stays as it is. The result holds for the current colour levels and mixing
  settings.

## 0.8.0 – 11 December 2026

- **Text fields: double click and right click.** In the desktop app, a double click in a
  text field selects the word under the pointer and a triple click all of its text. A
  right click (Ctrl+click on macOS) opens a menu with *Cut*, *Copy*, *Paste* and
  *Select all*; what cannot be used at the moment is greyed out. The menu also works
  with the arrow keys, Enter and Escape. (In the web app the browser's own fields already
  did this.)
- **Lists work with the keyboard.** In the palette list, the paint list, the colour library
  and the recipe list, Up and Down move a row, Page Up and Page Down a page, and Home and
  End go to the first and the last row; the list scrolls along. Click a list (or just
  point at it) to give it the keys, and Escape to let go. An orange outline shows the row
  you are on. Up and Down select the palette or the paint; Enter on a palette uses it for
  painting. In the colour library, Enter adds the colour to the palette, and Down in its
  search field goes on to the first colour found: type *cobalt*, press Down and Enter.
  In the recipe list, Up and Down highlight the colour levels on the picture one after
  another, and Enter turns the highlight off and on.
- **Menus work with the keyboard.** Dropdowns (palette, brand, crop shape) open with their
  current choice highlighted; Up and Down move the highlight, Enter picks it and Escape
  closes the menu. In the recently opened pictures, Delete or Backspace removes the
  highlighted picture from the list.
- **Scroll bars can be dragged.** The bars beside the colour library and the recipe list
  were only drawn; now their thumb can be dragged, and a click on the bar above or below
  it moves a page. The paint list has one too when its paints do not fit.

## 0.7.0 – 29 November 2026

- **A colour is not added to a palette twice.** Adding a library colour that the palette
  already has (the same name, pigment, transparency and brand) now selects the one that is
  there and says so, instead of adding a second copy.
- **Palettes follow your colour library.** Editing one of your own library colours now
  changes it in every palette that has it, and deleting it takes it out of those palettes
  too (the delete dialog names them). Before, palettes kept their own unchanged copy. A
  paint you save to your library with *Save to my colour library* is linked the same way.
  Paints added before this version are linked when they are an exact copy of a library
  colour.
- **Text fields edit like text fields.** In the desktop app, the cursor can now be moved
  with a click, the arrow keys, Home and End (and by words with Option on macOS, Ctrl
  elsewhere); Shift selects, and Cmd+A / C / X / V (Ctrl on Windows and Linux) select all,
  copy, cut and paste. Delete removes the character after the cursor, and held keys repeat.

## 0.6.1 – 29 November 2026

- **Deleting asks first.** *Delete* on a palette, or on a colour of your own library, now
  opens a dialog that says what will be gone and that it cannot be undone, with
  *Export first...* (saves all your palettes as a file, to import again if you want them
  back), *Cancel* and *Yes, delete it*. Before, a second click on the same button deleted it.
- **Import says what it did.** *Import...* now shows a dialog listing the palettes and
  colours it added, how many were already there, or that there was nothing new in the file
  (before, only a short message at the top, easy to miss). The first palette added is
  selected.

## 0.6.0 – 29 November 2026

- **Export and import palettes.** *Export...* on the Palettes screen saves all your palettes
  and your own library colours as one file (*PaletteCraft palettes.json*); *Import...* adds
  the palettes and colours of such a file. Use it to take your palettes from the web app on
  your phone to the desktop app, or the other way round, or to keep a backup. Importing
  never replaces anything: palettes and colours you already have are left out, and one
  whose name is taken comes in as *"Name (2)"*. A `palettes.json` from the desktop app's
  settings folder can be imported too.
- **Starts with your last settings.** The app now starts with the settings you used last
  (paint type and palette, method, levels, overlay, ...), so a new picture begins with
  them, instead of the app's fixed defaults. A picture opened again still gets its own.

## 0.5.0 – 28 November 2026

- **Close a picture.** A *Close* button beside the picture's name (on a phone: in place of
  *Sample* while a picture is open) closes it; its settings stay in the recent list.
- **Cancel a new colour.** A colour you have just added to your library (*+ New colour* or
  *Save to my colour library*) shows *Cancel* and *Save*: *Cancel* takes it out again.

- **Your own colour library.** The pigment library on the Palettes screen is now a colour
  library you can add to. *+ New colour* (or *Save to my colour library* on a palette
  paint) adds a colour with its name, pigment(s), transparency, colour, brand or library
  name (for example *My colours*) and what it is for: watercolor, acrylic and/or oil. Your
  colours have an *Edit* button and can be deleted; the 45 general colours stay fixed. Filter
  the library by brand and by use, search it, and group it by brand or by use. Your colours
  are saved with your palettes; a palette keeps its own copy of a colour you added to it.

- **Glazing.** A new *Method* switch beside the paints chooses between *Mix* (as before)
  and *Glaze*: each colour is then reached by painting transparent layers over one
  another. Watercolor recipes start with a wash of one paint on the paper; acrylic and oil
  recipes with one paint mixed with white, or the bare white ground. Up to two glazes of
  transparent or half-transparent paints go on top, for example *"Cobalt Blue, then
  Crimson, then Lemon Yellow"*, with the strength of each layer (*"like tea / like milk /
  light wash"*). Small chips beside each recipe, and beside the clicked spot's, show the
  colour after each layer. *Layers* sets how many paints a recipe may use. Each picture
  remembers its choice, and the PDF brochure lists the glazing recipes.

- **Spectral paint mixing.** Recipes and the mixing chart now mix paints wavelength by
  wavelength (spectral Kubelka-Munk) instead of only by red, green and blue, which comes
  closer to real paint: complementary colours neutralise to grey, a red with a blue leans
  violet, diluted greens stay green. Recipes may change. The *Mixing model* switch beside
  *Paints per mix* goes back to the earlier RGB mixing; each picture remembers its choice,
  and the PDF brochure names the model used.

- **Remove one picture from the recent list.** Each picture in the list beside
  *Open picture...* has a × that removes it, with its saved settings; the list stays open,
  so you can remove several. In the web app this also deletes its copy in the browser.
  *Clear recent list* still removes all of them.

- **Phones:** a message too long for one line at the bottom of the screen now takes two
  lines instead of being cut short.

## 0.4.0 – 21 November 2026

- **New name: PaletteCraft.** The app, its downloads and its website have a new name and
  address: [skrilic.github.io/PaletteCraft](https://skrilic.github.io/PaletteCraft/).
  Palettes and the recent list start empty under the new name.

## 0.3.2 – 20 November 2026

- **Recently opened pictures in the web app.** The arrow beside *Open picture...* now lists
  the last 10 pictures there too, each with its settings. The web app keeps a copy of
  them in the browser on your device; *Clear recent list* deletes them.
- **Whole recipes in a wide window.** A recipe with long paint names no longer gets cut
  off in the recipe list or under *Clicked spot*: it takes two lines, as on a phone.

## 0.3.1 – 20 November 2026

- **Open picture works in Safari and on iPhone and iPad.** In the web app the button did
  nothing in Safari and in every browser on iOS. *Export PDF* and *Support on Ko-fi* there
  now ask for one more tap instead of doing nothing.
- **Version and update check.** The top bar shows the app's version under its name. Click
  the name (on a phone, the logo) to see whether a newer version is out, with a link to
  download it; the web app reloads with the new version instead. The app asks GitHub only
  when you click; see the privacy policy.

## 0.3.0 – 20 November 2026

- **Web app for phones, tablets and any browser.** Open it at
  [skrilic.github.io/PaletteCraft/app/](https://skrilic.github.io/PaletteCraft/app/)
  and install it from the browser. It works without a network connection once opened.
- **Layout for phones and tablets.** On a narrow screen the app shows one pane at a time:
  the picture with the recipe of the spot you tapped, the picture settings, or the recipes.
  Lists and panes scroll by dragging.
- **Export PDF.** Saves a reference brochure: the picture, the value study, the contour
  drawing, your palette with its mixing chart and a recipe for every colour level.
- **Contours view.** A line drawing of the picture's edges, with adjustable detail. It can
  also be drawn on top of the other views.
- **Golden ratio grid.** A composition overlay with lines at 38.2% and 61.8%.
- **Recently opened pictures.** The arrow beside *Open picture...* lists the last 10
  pictures, and each picture remembers its crop, views, overlay and paints.
- **Match ratings explained.** Point at or tap a rating such as *good* to see what the
  colour difference means for your painting.
- **Support on Ko-fi.** A button in the top bar, if you would like to leave a tip.
- **Project website** with downloads, this changelog and a privacy policy. The web app
  moved to its own address, ending in `/app/`.

## 0.2.0 – 17 November 2026

- The app has its own icon on every system.
- Licensed as MIT or Apache-2.0, at your choice.

## 0.1.0 – 17 November 2026

The first version.

- **Palettes.** Build palettes for watercolour, acrylic and oil from a library of 45
  common pigments, or enter your own paints. Each palette shows a chart of its paints
  mixed in pairs.
- **Picture views.** Original, greyscale, value levels (2 to 10) and colour levels (2 to 24).
- **Crop** with free or fixed shapes.
- **Composition overlays.** Rule of thirds, Fibonacci spiral and a square grid.
- **Mixing recipes** for every colour level and any spot you click, made from the paints in
  your palette with a paint-mixing model (Kubelka-Munk), with a match rating.
- Downloads for Linux, macOS and Windows.
