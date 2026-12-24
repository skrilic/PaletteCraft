# CLAUDE.md

PaletteCraft: a Rust + macroquad desktop app that turns a reference picture
into value/colour studies, composition overlays and Kubelka-Munk mixing recipes from the
user's paint palettes. See README.md for the feature overview.

## Layout

- All source lives in `app/` (a single binary crate, edition 2024). Run cargo from `app/`.
- `app/vendor/miniquad/` is a patched miniquad 0.4.11 used via `[patch.crates-io]`.
- Root files `craft.json`, `feed.json`, `investigation.cany/`, `checks/`, `capture/` are
  state from the "Craft Anything" tool that generated the project. Do not edit them by hand.

## Commands (from `app/`)

```sh
cargo build
cargo test                                    # km.rs unit tests
cargo run -- --self-test shots/selftest.json  # scripted end-to-end test
cargo run -- --screenshot shots/now.png       # render sample landscape to PNG
cargo run -- --palettes                       # open on the Palettes screen
cargo run -- --palettes --my-colours --screenshot x.png   # with sample colours of your own library
cargo run -- <image path>                     # open with a picture
cargo run -- --screenshot x.png --window 390x780 --pane 2   # compact (phone) layout, pane 0-2
cargo run -- --glaze --medium oil --screenshot x.png   # glazing recipes, oil paints
cargo run -- --adjust --medium oil --view original --screenshot x.png   # Adjust for oil (--detail N: step 1-10)
./web/build.sh                                # web build (wasm32) into target/web/
python3 -m http.server -d target/web 8080     # serve it locally
```

- The self-test always exits 0. Read the JSON: every step must have `"passed": true`.
- `--screenshot` / `--self-test` open a real window and use `palette::default_store()`;
  they never read or write the user's `palettes.json` or `recent.json` (`App::persist` is false).
- After UI changes, run both the self-test and a screenshot and look at the PNG. Check the
  compact layout too (`--window 390x780`, `--pane 0..2`, with and without `--palettes`).
- The web build has no self-test or screenshot mode; check it in a browser. It needs
  `rustup target add wasm32-unknown-unknown`. Keep both `cargo build` and
  `cargo build --target wasm32-unknown-unknown` warning-free.

## Releases

- `.github/workflows/release.yml` builds on tag `v*` (Linux on ubuntu-22.04, universal
  macOS `.app` via `lipo` on macos-latest, Windows `.zip`) and publishes with `gh release create`.
  Tag must equal `app/Cargo.toml` version. Manual dispatch builds without publishing.
- `.github/workflows/web.yml` builds the website with the web app under `app/` and
  publishes it on GitHub Pages (Pages source: GitHub Actions). It runs on manual dispatch
  and as the last job of `release.yml` (after `gh release create`, so the download buttons
  find the new files); runs from a tag need the github-pages environment to allow `v*`.
- Website (`site/`, served at the Pages root): `build.py` (stdlib only) fills `layout.html`
  with `home.html`, `CHANGELOG.md` and `PRIVACY.md`, takes the download links from the
  latest release via `gh`, and copies the built web app into `app/`. Local build:
  `python3 site/build.py --app app/target/web` (output `_site/`, git-ignored).
  `site/make_images.py` renders the pictures in `site/img/` with the app (`--view`,
  `--window`). `layout.html` counts visits with GoatCounter (palettecraft.goatcounter.com;
  site pages only, never the web app): mention any change to it in `PRIVACY.md`. Update `CHANGELOG.md` with every user-visible change, and
  `PRIVACY.md` if what the app stores or sends changes.
  Web app icons (`app/web/icons/`) come from `make_icons.py` (`--web-only` renders just
  those; it falls back to `rsvg-convert` without Inkscape). `sw.js` lists every file it
  caches: add new web files there too.
- Packaging inputs live in `packaging/` (macOS `Info.plist` with `@VERSION@`, Linux
  `.desktop`, `release-notes.md` used as the release body).
- App icon: edit SVGs in `packaging/icon/` (`icon.svg` ≥64 px, `icon-32.svg`, `icon-16.svg`
  for small sizes), then run `python3 packaging/icon/make_icons.py` (Inkscape + Pillow) and
  commit the generated `app/assets/*` and `packaging/icon/{AppIcon.icns,icon-256.png}`.
  `main.rs` embeds the PNGs as the window icon (a unit test checks they decode);
  `app/build.rs` embeds `assets/icon.ico` into the Windows .exe via `winresource`.
- `Platform::linux_wm_class` ("palettecraft") must match `StartupWMClass`
  in the `.desktop` file.
- Linux builds need `libwayland-dev` + `pkg-config` (rfd links `libwayland-client`).
- Every build (desktop and web) draws its text in the embedded `assets/fonts/DejaVuSans.ttf`
  (`main.rs` `load_font`); release packages carry `LICENSE-DejaVu.txt` beside the app.
- `main.rs` sets `windows_subsystem = "windows"` for release builds, so stdout/stderr
  are invisible there; don't rely on console output for Windows diagnostics.

## Architecture

- `main.rs` – arg parsing, window config, main loop, screenshot capture. Sets
  `MINIQUAD_NO_ACTIVATE=1` in background modes.
- `app.rs` – `App` state (`Screen::{Palettes, Painting}`, `View`, crop, picked colour,
  incremental recipe search). Screens are split into `app/painting_view.rs` and
  `app/palettes_view.rs` as `impl App` blocks; so are `app/library.rs` (palettes, colour
  library list, `LibGroup` / `LibRow`), `app/picture.rs` (open, close, crop),
  `app/settings.rs` (recent list, `PictureSettings`), `app/derived.rs` (`update_derived`,
  `pick_at`), `app/top_bar.rs` (top bar, pane bar, toast); `app/recipe_text.rs` has the
  recipe and match-word text helpers. `app.rs` keeps the state, `App::new` and `frame`.
  Methods one of them calls in another are `pub(super)`. Every start opens on Painting; with no
  picture `empty_canvas` draws a card (`empty_open_image`, `empty_sample_image`; the
  starter palette is named when `first_start`). Desktop panels taller than the window
  scroll with `ui.scroll_px` + `ui.scrollbar_px` (`left_scroll`, `palette_scroll`,
  `editor_scroll`; their panel functions return the y where they end). The canvas zooms
  and pans (`App::zoom`, `pan`, `ZOOM_WHEEL` / `ZOOM_STEP` / `ZOOM_MAX`; reset in
  `image_changed`); `canvas_rect` is the zoomed picture, picking maps through it. Canvas
  corner controls (`original_peek`, `zoom_out`, `zoom_reset`, `zoom_in`) are hit-tested
  before the picture and left out when `clean_canvas` (`--view` screenshots);
  `peek_original` shows `orig_tex` while the button, O or Space is held. While cropping
  on the desktop a bar floats on the canvas (`canvas_crop_full`, `canvas_crop_apply`,
  `canvas_crop_cancel`). `View::Mixes` ("Palette mixes") draws the colour levels in their
  recipes' colours (`App::mix_colours`; redrawn when they change, `shown_mixes`);
  `View::is_levels` covers it and `Colours` wherever a level is clicked or shown. The keys 1 and 2 (`Input::screen_key`) switch screens in
  `App::frame`, only when no text field, menu or dialog has the keyboard.
  The desktop Painting screen's side panels fold into rails (`PANEL_RAIL`; buttons
  `left_panel_fold` / `right_panel_fold`, rails `left_panel_open` / `right_panel_open`):
  `App::left_open` / `right_open` hold the artist's choice, `None` = open from
  `PANELS_FOLD_W` on (`left_shown` / `right_shown`); crossing that width drops the choice.
- `ui.rs` – own immediate-mode widgets. Every widget registers its rect under a string id;
  `selftest.rs` clicks widgets by those ids. **Renaming a widget id breaks the self-test.**
  Popup items are `"<id>#<n>"`; `ui.tooltip` is drawn last in `Ui::end` (tabs = columns).
  `ui.tooltip_tappable` also opens on a tap and stays (`pinned_tip`) until the next press
  elsewhere, a second tap or Escape; `ui.info_button` draws a small (i) that does the same.
  Use it for labels whose explanation matters on touch screens (match ratings, layer chips).
  `ui.button_enabled` / `button_ex_enabled` grey a button out (no hover, no click) and list
  its id in `Ui::disabled` for the self-test; prefer that to a button that silently does
  nothing. `ui.wrap` breaks text into lines for a width (dialogs, the empty canvas card).
  `Ui::new` caches printable ASCII and a few symbols at `FONT_SIZES` in the font's glyph
  atlas: macroquad replaces the atlas texture when it grows, and text drawn earlier in
  that frame then binds a deleted texture (console errors on the web). Add a new text size
  or symbol there.
  `ui.clicked` fires on release without dragging (a tap), so drags can scroll on touch
  screens; use `ui.pressed_in` for things that are dragged (sliders, crop frame).
  Scroll with `ui.scroll_rows` (row lists) or `ui.scroll_px` (whole panes), not the wheel alone;
  a row list also gets `ui.scrollbar` (draggable thumb; its press sets `dragged`, so it is
  never a tap on the row beside it), a pixel-scrolled pane `ui.scrollbar_px`.
  Keyboard input comes as `Input::edits` (`Edit::{Char, Key(EditKey, shift), Paste}`) for
  text fields and `Input::nav` (`Nav::{Up, Down, PageUp, PageDown, Home, End, Delete}`) for
  lists and menus, both read from a macroquad input subscriber (key repeat, modifiers; Cmd
  on macOS, Ctrl elsewhere), plus `Input::enter` / `escape`. Consume a key you act on
  (`std::mem::take`), so nothing later in the frame acts on it too.
  `Ui::text_field` keeps a cursor and selection (`caret`, `anchor`, `field_scroll`); copied
  text goes to `ui.copied`, which `main` puts on the clipboard (not in the self-test).
  A double (triple) tap selects a word (all): `Ui::taps`, counted in `begin` within
  `DOUBLE_TAP_S`. `Input::right` (right button; Ctrl+click on macOS) opens the field's menu,
  popup `<id>_menu` (Cut, Copy, Paste, Select all; `Popup::disabled` greys items out); its
  Paste reads `Ui::clipboard()`, which in the self-test is `Ui::test_clipboard` (`main`
  copies `ui.copied` into it), never the system clipboard.
  Lists get the keyboard with `ui.list_keys(id, rect, rows, page, first, cursor, pick)`
  (ids `palette_rows`, `paint_rows`, `lib_rows`, `recipe_list`): it returns `ListKeys`
  (`moved`, `enter`, `ring`: draw `ui::focus_ring` on the cursor's row); the App keeps the
  cursor (`edit_palette`, `edit_paint`, `lib_cursor`, `highlight` / `recipe_cursor`) and
  scrolls with `ui::scroll_to_show` (compact panes: `App::pane_show`). `Ui::list_focus` is
  the clicked list, else the one under the pointer gets the keys; text fields and an open
  menu (`Popup::hot`, keys in `Ui::popup_keys`) come first. `ui.field_down(id)` hands
  Down from a text field to the list under it (the library search). `Input::tab` (Tab /
  Shift+Tab) moves `focus` to the next / previous text field in `prev_field_order` (fields
  in the order drawn last frame) and selects its text.
- Compact layout (`App::compact()`, window narrower than `COMPACT_W`): one pane at a time,
  picked in the pane bar (`pane_painting` / `pane_palettes`). Panels lay out by their rect's
  width, so the same panel functions serve both layouts; content scrolled under the bars is
  covered by them and `ui.set_clip_top` keeps it from reacting. On the Recipes pane the
  mixing options fold behind a summary (`recipes_options_open`, button
  `compact_mix_options`). The self-test runs at 1400 x 880 only, so it does not cover the
  compact layout, nor the Painting left panel's scrolling (it fits there; the palette
  column's scrolling is tested with more palettes).
- `selftest.rs` – queue of `Action`s (click, drag, type, wait, check, plus hover, hold,
  wheel, Tab and the screen keys) producing synthetic `Input` per frame; checks read `App`
  state directly. `Hold` leaves the button down until the next action; checks of the
  pointer-only parts read `App::chart_tip` (mixing chart) and `Ui::tooltip_text`.
- `km.rs` – two-constant Kubelka-Munk per channel: `MixModel::Spectral` (default, the
  `spectral::BANDS` wavelength bands) or `MixModel::Rgb` (linear RGB); `Mixer::new(palette,
  model)`. Watercolor = film over paper
  (`PAPER`), lightened by `WATER_LOADS`; acrylic/oil = `r_inf`, lightened with white
  (`WHITE_PARTS`). Recipe search is time-sliced (`RECIPE_BUDGET_MS` per frame).
  The model is `App::mix_model`, kept in `PictureSettings` (`#[serde(default)]`).
  Glazing: `Method::{Mix, Glaze}` (`App::method`, also in `PictureSettings`); build the
  recipe mixer with `App::recipe_mixer()` (= `Mixer::new(..).with_method(..)`) so every
  `find` caller uses the same method. `find_glaze` stacks KM films (`film_rt` + `over`)
  of non-opaque paints on a first layer, at `GLAZE_LOADS` x the paint's `Mixer::glaze_full`
  (acrylic/oil: thinnest film passing `FULL_GLAZE_T2` in its most absorbed band or within
  `FULL_GLAZE_DE` of the masstone); `Recipe::glazes`
  holds them, `Mixer::stages` gives the colour after each layer, and `part_pieces` /
  `describe_lighten` word layered recipes (ASCII only: the PDF uses Helvetica).
- `adjust.rs` – "Adjust for <medium>" (button `adjust_picture`, slider `adjust_detail`, in
  the left panel's ADJUST section, `App::adjust_section`): one preset per `Medium` (`preset`:
  the medium's darkest L* to the paper / white paint, shadows, highlights, contrast, default
  detail step) applied by `apply(img, medium, detail)` to the working copy: a white balance
  that keeps casts within `WB_TOLERANCE`, lightness split by self-guided filters (`guided`,
  `box_mean`) into base, mid (clarity) and fine (texture) detail, tones on the base, detail
  steps `DETAIL_MIN..=DETAIL_MAX`, chroma softened, gamut fit. `LoadedImage::plain` is the
  working copy as taken ("Hold: Original" shows it, also in the Original view when
  adjusted), `work` the adjusted one everything else uses, `adjusted` what it was adjusted
  for; `LoadedImage::recrop` / `set_adjust` build them. `App::adjust` / `adjust_detail` are
  in `PictureSettings`; `update_derived` adjusts again when `wanted_adjust()` differs (medium,
  switch, detail), keeping zoom, view and clicked spot (`readjust`), but not while the
  pointer is held (`pointer_held`: the Detail slider applies when let go; ~0.1 s a step on
  the web). `colour::lin_to_srgb8` reads a threshold table (`u8_table`) that gives exactly
  the formula's codes.
- `fewer.rs` – "Fewer paints..." (button `fewer_paints` at the end of the palette strip,
  whose paints `strip_paint_<i>` open in the paint editor):
  `FewerPaints` looks for the fewest palette paints whose recipes for the colour levels
  stay `as_good` as the whole palette's (same `match_band`, dE within `FEWER_DE_SLACK`):
  unused paints go, then greedy rounds try each kept paint without it (`Mixer::only`: same
  paint indices, fewer candidates and films; only the levels whose recipe `uses` it are
  searched again). Time-sliced in `update_derived` while `App::fewer` is set; it starts
  from `App::recipes`. `app/fewer_view.rs` starts it and words it in the modal dialog
  (`Confirm::FewerPaints`; `App::fewer_lines` rewrites the text every frame; buttons
  `dialog_cancel`, `dialog_update` "Update palette" ("Update" when narrow),
  `dialog_confirm` "Use N paints", `dialog_ok` when every paint is needed);
  `use_fewer_paints` adds "<palette> for <picture>" (`palette::free_name`), or picks a
  palette with just those paints, and uses it for the picture; `update_fewer_paints`
  removes the paints not needed from the palette itself (every picture using it).
- `spectral.rs` – sRGB → smoothest reflectance curve (Burns' LHTSS, Newton, cached per
  colour), curve → linear sRGB (CIE 1931 multi-lobe fit, 6504 K black body, rows scaled
  so a white reflector is white). Unit tests round-trip the whole sRGB cube.
- `imgproc.rs` – working copy capped at `WORK_MAX_SIDE`; crops apply to the full original.
  Colour levels = seeded k-means++ in Lab (deterministic).
- `colour.rs` – sRGB/linear/Lab, CIE76 ΔE, HSL (`srgb8_to_hsl` / `hsl_to_srgb8`, for the
  colour editors' RGB / HSL switch `<id>_colour_mode`, `App::hsl_mode`). `palette.rs` – `Paint`, `Palette`, `Store`,
  45-pigment `LIBRARY` (fixed, brand "General"), JSON persistence through `storage.rs`.
  A palette `Paint` has a `brand` (empty for typed-in paints, "General" for the general
  library); `Paint::is_colour` (name, pigment, transparency, brand; no case or surrounding
  spaces) says which library colour it is. `add_to_palette` does not add one twice; edits
  in the library editor go to those paints through `App::update_palette_copies` (found once
  per editing, `App::lib_copies`, cleared by `palettes_changed`), deleting the colour
  calls `Store::remove_from_palettes`. `Store::fill_paint_brands` gives paints saved without
  a brand the brand of the colour they are an exact copy of (on load and import).
  The artist's own colours are `Store::library: Vec<LibColour>` (`#[serde(default)]`, saved in
  `palettes.json`; brand, `uses`). `App::library_rows()` builds the filtered, grouped list
  (`LibRow`, `LibGroup`) for both the UI and the self-test; `App::lib_edit` switches the
  right column of the Palettes screen from the paint editor to the library-colour editor
  (widget ids `libc_*`, list ids `lib_*`). `--my-colours` seeds `sample_library()` for screenshots.
  "Export..." / "Import..." (`export_palettes` / `import_palettes`) write and read all palettes
  plus `Store::library` as one JSON file (`Store::export_json` / `import_json`; import only adds:
  identical ones, also earlier "Name (2)" copies, are skipped, a taken name gets " (2)"; a
  plain `palettes.json` imports too). On the web the file comes through palettecraft.js
  `pc_open_palettes` and `web::take_palettes` (main loop). `App::palette_file_override` (set by
  the self-test) replaces both file dialogs with a temp file. `app/dialog.rs`: one modal
  `App::dialog` (drawn after the About dialog, everything under it covered) for delete
  confirmations (`Confirm::{DeletePalette, DeleteLibColour}`, buttons `dialog_export`,
  `dialog_cancel`, `dialog_confirm`; `App::confirmed` deletes), "Fewer paints..."
  (`Confirm::FewerPaints`, see `fewer.rs`) and notices (`dialog_ok`), e.g. the import
  result. `recent.rs` – recently opened pictures with their `PictureSettings`
  (`recent.json` beside `palettes.json`). `App` stores the settings each frame no mouse button is held (`remember_settings`): always as
  `Recent::last` (without crop and clicked spot), and for the open picture, also in
  `set_image` before switching; `open_path` restores a picture's, and `App::new` starts with
  `Recent::start_settings()` (only when `persist`, so screenshots and the self-test are not
  affected). The web build keys its pictures as
  `browser-<hash>/<name>` (`recent::browser_key`) and keeps copies of those in the menu in
  IndexedDB (palettecraft.js `pc_picture_store` / `pc_pictures_keep` / `pc_picture_load`); a
  picture opened from the menu comes back through `web::take_picture` (empty when gone). A new per-picture setting goes in
  `PictureSettings`, `App::picture_settings` and `App::apply_settings`.
- `storage.rs` – named JSON texts: files in `dirs::config_dir()/PaletteCraft/` on
  the desktop, `localStorage` keys `PaletteCraft/<name>` on the web.
- Web build (`target_arch = "wasm32"`): `web.rs` declares JS imports implemented in
  `web/palettecraft.js`, a miniquad plugin loaded after the vendored `gl.js` (open picture via
  `<input type=file>`, PDF as a download, local storage, and a see-through `<input>` laid over
  each visible text field so phones show their keyboard; `Ui::text_field` reports its rect
  every frame and `Ui::end` hides the inputs of fields not drawn). Keys typed in such an
  input do not reach the canvas: palettecraft.js passes Down on to the app
  (`wasm_exports.key_down`) and `web::blur_field` gives the focus back. When the browser no
  longer counts an action as the user's (`navigator.userActivation`), palettecraft.js shows a small
  sheet with a real button for one more tap. WebKit (Safari, every iOS browser) opens a
  file chooser only inside the click or tap handler itself, so palettecraft.js always shows the
  sheet there, and `Ui::picture_button` / `picture_button_ex` ("Open picture...", also on
  the empty canvas; one label per button drawn in a frame) lays a see-through `<label>`
  for the file input over the button each frame, so the tap goes straight to the browser.
  `web::frame_end` (in `Ui::end`) hides the inputs and labels not drawn this frame. `rfd` and `dirs` are desktop-only
  dependencies; code using them is `cfg`-gated. Don't use `std::time::{Instant, SystemTime}`
  (they panic in wasm); use `miniquad::date::now()`. Bump `PLUGIN_VERSION` in `web.rs` together with `version`
  in `palettecraft.js` when the import list changes.
- `update.rs` – update check: `VERSION` (from Cargo.toml), `UpdateCheck` asks GitHub's
  latest-release API for `tag_name`, only when the user clicks the app's name (compact:
  the logo, widget id `about`). Desktop: a thread with `ureq` (desktop-only dependency);
  web: `fetch` in palettecraft.js. `app/update_view.rs` draws the "About" dialog; while it is open
  `Ui::set_covered` keeps everything under it (and the web inputs) from reacting. "Download"
  opens the website (`DOWNLOAD_URL`); on the web "Update now" reloads through the service
  worker. `cargo test -- --ignored` runs the one test that needs the network. The check is
  described in `PRIVACY.md`: update it if what is sent changes.
- `links.rs` – `open_url` (desktop: `open` / `xdg-open` / `cmd /C start`; web: palettecraft.js) and
  `KOFI_URL`, used by the "Support on Ko-fi" button (top bar; compact layout: bottom of
  the Palettes pane). `.github/FUNDING.yml` has the same Ko-fi page.
- `grid.rs` – rule of thirds, golden ratio (phi) grid, Fibonacci spiral, square grid overlays.
  `Overlay` is serialised in `recent.json`: add new kinds at the end of the enum.
- `pdf.rs` – minimal PDF writer (JPEG images, shapes, Helvetica text with built-in widths).
  `app/export.rs` lays out the reference brochure; "Export PDF" uses the rfd save dialog,
  or `App::export_path_override` (set to a temp file by the self-test).

## Conventions

- Model and UI constants are documented in `app/MECHANICS.md` and `app/mechanics.json`
  with a source (request or estimated). When you change a constant, update both files.
- Use British "colour" in code and UI text.
- Keep the build warning-free, including the vendored miniquad.

## Vendored miniquad

Local changes vs upstream 0.4.11 (keep this list current when touching `vendor/`):

1. `src/native/macos.rs`: honour `MINIQUAD_NO_ACTIVATE` (don't activate/focus the window).
2. `src/lib.rs`: `set_or_replace_display` is `#[cfg(target_os = "android")]` (dead code elsewhere).
3. `src/native/linux_x11/clipboard.rs`: `MESSAGE` is a `Mutex<Option<String>>` instead of
   `static mut` (fixes the `static_mut_refs` warning).
4. `src/native/wasm.rs`: the `resize` export re-reads `dpi_scale()` (browser zoom or a move
   to another screen changes `devicePixelRatio`; upstream keeps the value from start-up).
5. `js/gl.js`: `resize()` also calls `on_resize` when `dpi_scale()` changed since the canvas
   was last sized (`resize_dpr`): browser zoom changes it and the canvas's CSS size
   together, so its size in pixels can stay the same.
