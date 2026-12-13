// PaletteCraft, web build: the browser side of src/web.rs, as a miniquad
// plugin. Load after gl.js and before load(...).
"use strict";

(function () {
    const encoder = new TextEncoder();
    const decoder = new TextDecoder();
    const bytes = (ptr, len) => new Uint8Array(wasm_memory.buffer, ptr, len);
    const text = (ptr, len) => decoder.decode(bytes(ptr, len).slice());

    // Browsers open a file chooser or start a download only shortly after a click or tap.
    // App buttons react when released, a frame later, which is normally still in time; when
    // the browser says it is not (navigator.userActivation), a small sheet with a real
    // button asks for one more tap. WebKit (Safari, and every browser on iOS) reports the
    // click as recent but still refuses anything not done inside its event handler, so
    // there the sheet is always shown.
    const webkit = /^Apple/.test(navigator.vendor || "");

    function inTime() {
        if (webkit) return false;
        const ua = navigator.userActivation;
        return ua ? ua.isActive : !window.matchMedia("(pointer: coarse)").matches;
    }

    function runInGesture(label, action) {
        if (inTime()) {
            action();
            return;
        }
        const sheet = document.createElement("div");
        sheet.className = "pc-sheet";
        const box = document.createElement("div");
        const go = document.createElement("button");
        go.textContent = label;
        go.className = "pc-go";
        const cancel = document.createElement("button");
        cancel.textContent = "Cancel";
        const close = () => sheet.remove();
        go.addEventListener("click", () => { close(); action(); });
        cancel.addEventListener("click", close);
        sheet.addEventListener("click", (e) => { if (e.target === sheet) close(); });
        box.append(go, cancel);
        sheet.append(box);
        document.body.appendChild(sheet);
    }

    // ---------- open a picture ----------

    // A see-through label for the file input lies over each "Open picture..." button
    // (pc_picture_button, one label per button drawn this frame), so the click or tap itself
    // opens the chooser, as WebKit requires. pc_open_picture is for the app asking at another
    // time; it goes through the sheet when needed.
    let input = null;
    const picks = []; // labels, reused frame after frame
    let picksUsed = 0; // labels placed this frame
    let picture = null; // { name: Uint8Array, data: Uint8Array } until the app takes it

    function chooser() {
        if (input == null) {
            input = document.createElement("input");
            input.type = "file";
            input.accept = "image/*";
            input.id = "pc-file";
            // hidden from view but not display: none, which some WebKit versions won't open
            input.className = "pc-file";
            input.addEventListener("change", async () => {
                const file = input.files[0];
                input.value = "";
                const canvas = document.getElementById("glcanvas");
                if (canvas) canvas.focus();
                if (file) {
                    const data = new Uint8Array(await file.arrayBuffer());
                    picture = { name: encoder.encode(file.name), data };
                }
            });
            document.body.append(input);
        }
        return input;
    }

    // The label for the next "Open picture..." button of this frame.
    function nextPick() {
        chooser();
        if (picksUsed === picks.length) {
            const pick = document.createElement("label");
            pick.htmlFor = input.id;
            pick.className = "pc-pick";
            document.body.append(pick);
            picks.push(pick);
        }
        return picks[picksUsed++];
    }

    // ---------- import palettes ----------

    // "Import palettes..." chooses a JSON file; its text waits here until the app takes it.
    let paletteInput = null;
    let paletteText = null; // Uint8Array until the app takes it

    function paletteChooser() {
        if (paletteInput == null) {
            paletteInput = document.createElement("input");
            paletteInput.type = "file";
            paletteInput.accept = ".json,application/json";
            paletteInput.className = "pc-file";
            paletteInput.addEventListener("change", async () => {
                const file = paletteInput.files[0];
                paletteInput.value = "";
                const canvas = document.getElementById("glcanvas");
                if (canvas) canvas.focus();
                if (file) paletteText = new Uint8Array(await file.arrayBuffer());
            });
            document.body.append(paletteInput);
        }
        return paletteInput;
    }

    // ---------- copies of recently opened pictures ----------

    // A browser cannot open a file again by its path, so the app keeps a copy of each picture
    // in its recent menu here, under the picture's key in the recent list.
    let pictureDb = null;

    function pictures(mode, use) {
        if (pictureDb == null) {
            pictureDb = new Promise((resolve, reject) => {
                const open = indexedDB.open("PaletteCraft", 1);
                open.onupgradeneeded = () => open.result.createObjectStore("pictures");
                open.onsuccess = () => resolve(open.result);
                open.onerror = () => reject(open.error);
            });
        }
        return pictureDb.then((db) => new Promise((resolve, reject) => {
            const tx = db.transaction("pictures", mode);
            const request = use(tx.objectStore("pictures"));
            tx.oncomplete = () => resolve(request ? request.result : undefined);
            tx.onerror = tx.onabort = () => reject(tx.error);
        }));
    }

    // ---------- text fields ----------

    // Each text field of the app gets a real input placed over it, see-through until it has
    // the focus, so that tapping a field brings up the phone's or tablet's keyboard.
    const fields = new Map(); // id -> { el, typed: string | null }
    const seen = new Set();
    let typedOut = null;

    function field(id) {
        let f = fields.get(id);
        if (f) return f;
        const el = document.createElement("input");
        el.type = "text";
        el.className = "pc-field";
        el.maxLength = 60;
        el.autocomplete = "off";
        el.spellcheck = false;
        f = { el, typed: null };
        el.addEventListener("input", () => { f.typed = el.value; });
        el.addEventListener("keydown", (e) => {
            if (e.key === "Enter" || e.key === "Escape") el.blur();
            // keys go to the input, not to the canvas: hand Down to the app too, which may go
            // on from the field to the list under it (and then blurs the field)
            if (e.key === "ArrowDown" && !e.shiftKey && !e.altKey && !e.ctrlKey && !e.metaKey && typeof wasm_exports !== "undefined") {
                wasm_exports.key_down(264, 0, e.repeat);
            }
        });
        el.addEventListener("blur", () => {
            const canvas = document.getElementById("glcanvas");
            if (canvas) canvas.focus();
        });
        document.body.appendChild(el);
        fields.set(id, f);
        return f;
    }

    // ---------- update check ----------

    // "ok\t<tag>" or "err\t<reason>" once GitHub has answered, until the app takes it.
    let updateAnswer = null;

    async function latestTag(url) {
        try {
            const response = await fetch(url, { headers: { Accept: "application/vnd.github+json" }, cache: "no-store" });
            if (!response.ok) return "err\tGitHub answered " + response.status;
            const tag = (await response.json()).tag_name;
            return typeof tag === "string" ? "ok\t" + tag : "err\tno version in GitHub's answer";
        } catch (e) {
            return "err\tno connection to GitHub";
        }
    }

    // Reloads the page with the newest build: the service worker serves its cached copy,
    // so it first looks for a new one and lets that take over (sw.js skips waiting).
    async function reloadApp() {
        const sw = navigator.serviceWorker;
        if (sw && sw.controller) {
            try {
                const reg = await sw.getRegistration();
                if (reg) {
                    await reg.update();
                    if (reg.installing || reg.waiting) {
                        await new Promise((done) => {
                            sw.addEventListener("controllerchange", done, { once: true });
                            setTimeout(done, 10000);
                        });
                    }
                }
            } catch (e) {
                // offline or no service worker: a plain reload
            }
        }
        location.reload();
    }

    // ---------- local storage ----------

    // pc_storage_len encodes the value; pc_storage_get then copies that same encoding.
    let stored = null;

    function register_plugin(importObject) {
        const env = importObject.env;

        env.pc_text_field = (idPtr, idLen, x, y, w, h, valuePtr, valueLen, phPtr, phLen) => {
            const id = text(idPtr, idLen);
            const f = field(id);
            const el = f.el;
            seen.add(id);
            el.style.display = "block";
            el.style.left = x + "px";
            el.style.top = y + "px";
            el.style.width = w + "px";
            el.style.height = h + "px";
            el.placeholder = text(phPtr, phLen);
            const focused = document.activeElement === el;
            if (f.typed !== null) {
                typedOut = encoder.encode(f.typed);
                f.typed = null;
                return ((typedOut.length + 1) << 1) | (focused ? 1 : 0);
            }
            const value = text(valuePtr, valueLen);
            if (!focused && el.value !== value) el.value = value;
            return focused ? 1 : 0;
        };
        env.pc_text_field_take = (outPtr) => {
            if (typedOut != null) bytes(outPtr, typedOut.length).set(typedOut);
            typedOut = null;
        };
        env.pc_blur_field = () => {
            const el = document.activeElement;
            if (el && el.classList.contains("pc-field")) el.blur();
        };
        env.pc_frame_end = () => {
            for (const [id, f] of fields) {
                if (!seen.has(id) && f.el.style.display !== "none") {
                    if (document.activeElement === f.el) f.el.blur();
                    f.el.style.display = "none";
                }
            }
            seen.clear();
            for (let i = picksUsed; i < picks.length; i++) {
                if (picks[i].style.display !== "none") picks[i].style.display = "none";
            }
            picksUsed = 0;
        };

        env.pc_picture_button = (x, y, w, h) => {
            const pick = nextPick();
            pick.style.display = "block";
            pick.style.left = x + "px";
            pick.style.top = y + "px";
            pick.style.width = w + "px";
            pick.style.height = h + "px";
        };
        env.pc_open_picture = () => runInGesture("Choose a picture", () => chooser().click());
        env.pc_picture_len = () => (picture == null ? -1 : picture.data.length);
        env.pc_picture_name_len = () => (picture == null ? 0 : picture.name.length);
        env.pc_picture_store = (keyPtr, keyLen, dataPtr, dataLen) => {
            const key = text(keyPtr, keyLen);
            const data = bytes(dataPtr, dataLen).slice();
            pictures("readwrite", (store) => store.put(data, key)).catch(() => {
                // storage full or turned off: the picture is just not in the menu next time
            });
        };
        env.pc_pictures_keep = (keysPtr, keysLen) => {
            const keep = new Set(text(keysPtr, keysLen).split("\n"));
            pictures("readwrite", (store) => {
                const all = store.getAllKeys();
                all.onsuccess = () => all.result.filter((k) => !keep.has(k)).forEach((k) => store.delete(k));
            }).catch(() => {});
        };
        env.pc_picture_load = (keyPtr, keyLen, namePtr, nameLen) => {
            const key = text(keyPtr, keyLen);
            const name = bytes(namePtr, nameLen).slice();
            pictures("readonly", (store) => store.get(key))
                .catch(() => undefined)
                .then((data) => { picture = { name, data: data instanceof Uint8Array ? data : new Uint8Array(0) }; });
        };
        env.pc_picture_take = (dataPtr, namePtr) => {
            if (picture == null) return;
            bytes(dataPtr, picture.data.length).set(picture.data);
            bytes(namePtr, picture.name.length).set(picture.name);
            picture = null;
        };

        env.pc_open_palettes = () => runInGesture("Choose a palettes file", () => paletteChooser().click());
        env.pc_palettes_len = () => (paletteText == null ? -1 : paletteText.length);
        env.pc_palettes_take = (outPtr) => {
            if (paletteText != null) bytes(outPtr, paletteText.length).set(paletteText);
            paletteText = null;
        };

        env.pc_open_url = (urlPtr, urlLen) => {
            const url = text(urlPtr, urlLen);
            runInGesture("Open " + new URL(url).host, () => window.open(url, "_blank", "noopener"));
        };

        env.pc_check_update = (urlPtr, urlLen) => {
            updateAnswer = null;
            latestTag(text(urlPtr, urlLen)).then((answer) => { updateAnswer = encoder.encode(answer); });
        };
        env.pc_update_len = () => (updateAnswer == null ? -1 : updateAnswer.length);
        env.pc_update_take = (outPtr) => {
            if (updateAnswer != null) bytes(outPtr, updateAnswer.length).set(updateAnswer);
            updateAnswer = null;
        };
        env.pc_reload_app = () => { reloadApp(); };

        env.pc_save_file = (namePtr, nameLen, mimePtr, mimeLen, dataPtr, dataLen) => {
            const name = text(namePtr, nameLen);
            const blob = new Blob([bytes(dataPtr, dataLen).slice()], { type: text(mimePtr, mimeLen) });
            runInGesture("Save " + name, () => {
                const url = URL.createObjectURL(blob);
                const a = document.createElement("a");
                a.href = url;
                a.download = name;
                document.body.appendChild(a);
                a.click();
                a.remove();
                setTimeout(() => URL.revokeObjectURL(url), 60000);
            });
        };

        env.pc_storage_len = (keyPtr, keyLen) => {
            let value = null;
            try {
                value = window.localStorage.getItem(text(keyPtr, keyLen));
            } catch (e) {
                // storage turned off (private mode in some browsers)
            }
            stored = value == null ? null : encoder.encode(value);
            return stored == null ? -1 : stored.length;
        };
        env.pc_storage_get = (keyPtr, keyLen, outPtr) => {
            if (stored != null) bytes(outPtr, stored.length).set(stored);
            stored = null;
        };
        env.pc_storage_set = (keyPtr, keyLen, valuePtr, valueLen) => {
            try {
                window.localStorage.setItem(text(keyPtr, keyLen), text(valuePtr, valueLen));
                return 1;
            } catch (e) {
                return 0;
            }
        };
    }

    function on_init() {
        const loading = document.getElementById("loading");
        if (loading) loading.remove();
        // Installed as an app: ask the browser not to clear the saved palettes when it
        // runs short of space (some browsers would ask the user on a plain web page).
        if (window.matchMedia("(display-mode: standalone)").matches && navigator.storage && navigator.storage.persist) {
            navigator.storage.persist();
        }
    }

    miniquad_add_plugin({ register_plugin, on_init, name: "pc", version: 8 });
})();
