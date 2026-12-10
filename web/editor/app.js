"use strict";

const TOKEN_KEY = "battlestations-editor-token";
const NAV_ITEMS = [
  { id: "song", label: "Songs" },
  { id: "set", label: "Sets" },
  { id: "midi_devices", label: "MIDI" },
  { id: "patch_bank", label: "Patches" },
  { id: "theme", label: "Themes" },
  { id: "settings", label: "Settings" },
];

const state = {
  catalog: [],
  activeKind: "song",
  selectedPath: null,
  loaded: null,
  dirty: false,
  view: "form",
  busy: false,
};

const $ = (id) => document.getElementById(id);
const elements = {
  nav: $("entity-nav"),
  catalog: $("catalog-list"),
  search: $("catalog-search"),
  editor: $("editor"),
  empty: $("empty-state"),
  form: $("form-view"),
  preview: $("preview-view"),
  raw: $("raw-json"),
  status: $("status-message"),
  statusBar: $("status-bar"),
  token: $("token-input"),
};

function requestText(label, initialValue = "") {
  const dialog = $("text-dialog");
  const input = $("text-dialog-input");
  $("text-dialog-label").textContent = label;
  input.value = initialValue;
  return new Promise((resolve) => {
    const cleanup = () => {
      $("text-dialog-form").removeEventListener("submit", submit);
      $("text-dialog-cancel").removeEventListener("click", cancel);
      dialog.removeEventListener("cancel", cancelEvent);
    };
    const submit = (event) => {
      event.preventDefault();
      const value = input.value.trim();
      cleanup();
      dialog.close();
      resolve(value || null);
    };
    const cancel = () => {
      cleanup();
      dialog.close();
      resolve(null);
    };
    const cancelEvent = (event) => {
      event.preventDefault();
      cancel();
    };
    $("text-dialog-form").addEventListener("submit", submit);
    $("text-dialog-cancel").addEventListener("click", cancel);
    dialog.addEventListener("cancel", cancelEvent);
    dialog.showModal();
    requestAnimationFrame(() => {
      input.focus();
      input.select();
    });
  });
}

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function titleize(value) {
  return String(value)
    .replace(/_/g, " ")
    .replace(/\b\w/g, (letter) => letter.toUpperCase());
}

function kindLabel(kind) {
  return NAV_ITEMS.find((item) => item.id === kind)?.label ?? titleize(kind);
}

function getToken() {
  return sessionStorage.getItem(TOKEN_KEY) || "";
}

function displayName(entry) {
  const basename = entry.path.split("/").pop() || entry.path;
  return basename.replace(/\.(yaml|yml|json)$/i, "");
}

function setStatus(message, level = "") {
  elements.status.textContent = message;
  elements.statusBar.className = `status-bar ${level}`.trim();
}

function apiPath(path) {
  return `/api/documents/${encodeURIComponent(path)}`;
}

async function api(path, options = {}) {
  const headers = new Headers(options.headers || {});
  const token = getToken();
  if (token) headers.set("Authorization", `Bearer ${token}`);
  if (options.body !== undefined && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }
  const response = await fetch(path, { ...options, headers });
  if (!response.ok) {
    let detail = `${response.status} ${response.statusText}`.trim();
    const contentType = response.headers.get("content-type") || "";
    try {
      const payload = contentType.includes("json") ? await response.json() : await response.text();
      if (typeof payload === "string" && payload) detail = payload;
      else if (payload?.error) detail = payload.error;
      else if (payload?.message) detail = payload.message;
      else if (payload) detail = JSON.stringify(payload);
    } catch {
      // The status is still useful when an error body is not decodable.
    }
    const error = new Error(detail);
    error.status = response.status;
    throw error;
  }
  return response;
}

async function apiJson(path, options) {
  const response = await api(path, options);
  if (response.status === 204) return null;
  const text = await response.text();
  return text ? JSON.parse(text) : null;
}

function setBusy(busy) {
  state.busy = busy;
  ["save-button", "validate-button", "download-selected", "download-all", "refresh-button", "new-document"].forEach((id) => {
    $(id).disabled = busy;
  });
  if (!busy) elements.editor.setAttribute("aria-busy", "false");
  else elements.editor.setAttribute("aria-busy", "true");
}

async function withBusy(label, operation) {
  if (state.busy) return;
  setBusy(true);
  setStatus(label);
  try {
    await operation();
  } catch (error) {
    const prefix = error.status === 401 ? "Authentication failed: " : "";
    setStatus(`${prefix}${error.message}`, "error");
  } finally {
    setBusy(false);
  }
}

function renderNav() {
  elements.nav.replaceChildren();
  NAV_ITEMS.forEach((item) => {
    const button = el("button", `nav-button${item.id === state.activeKind ? " active" : ""}`, item.label);
    button.type = "button";
    button.setAttribute("aria-current", item.id === state.activeKind ? "page" : "false");
    button.addEventListener("click", () => {
      state.activeKind = item.id;
      renderNav();
      renderCatalog();
      const first = filteredCatalog()[0];
      if (first && state.selectedPath !== first.path) loadDocument(first.path);
    });
    elements.nav.append(button);
  });
}

function filteredCatalog() {
  const query = elements.search.value.trim().toLowerCase();
  return state.catalog.filter((entry) =>
    entry.kind === state.activeKind &&
    (!query || `${entry.path} ${entry.kind}`.toLowerCase().includes(query))
  );
}

function renderCatalog() {
  elements.catalog.replaceChildren();
  const entries = filteredCatalog();
  if (!entries.length) {
    elements.catalog.append(el("p", "catalog-empty", "No matching documents. Refresh the catalog or try another type."));
    return;
  }
  entries.forEach((entry) => {
    const button = el("button", `catalog-item${entry.path === state.selectedPath ? " active" : ""}`);
    button.type = "button";
    button.setAttribute("role", "listitem");
    button.append(el("span", "catalog-name", displayName(entry)));
    button.append(el("span", "catalog-kind", entry.path));
    button.title = `${kindLabel(entry.kind)} · ${entry.bytes ?? 0} bytes · ${entry.revision || "no revision"}`;
    button.addEventListener("click", () => loadDocument(entry.path));
    elements.catalog.append(button);
  });
}

async function refreshCatalog() {
  await withBusy("Loading catalog…", async () => {
    const catalog = await apiJson("/api/catalog");
    if (!Array.isArray(catalog)) throw new Error("Catalog response must be a JSON array.");
    state.catalog = catalog;
    renderCatalog();
    setStatus(`${catalog.length} document${catalog.length === 1 ? "" : "s"} loaded`, "success");
  });
}

function confirmDiscard() {
  return !state.dirty || window.confirm("Discard unsaved changes and open another document?");
}

async function loadDocument(path) {
  if (path !== state.selectedPath && !confirmDiscard()) return;
  await withBusy(`Loading ${path}…`, async () => {
    const loaded = await apiJson(apiPath(path));
    if (!loaded?.document?.kind || !Object.hasOwn(loaded.document, "content")) {
      throw new Error("LoadedDocument is missing the tagged document { kind, content }.");
    }
    state.loaded = loaded;
    state.selectedPath = loaded.path || path;
    state.activeKind = loaded.kind || loaded.document.kind;
    state.dirty = false;
    renderNav();
    renderCatalog();
    renderEditor();
    setStatus(`Loaded ${state.selectedPath}`, "success");
  });
}

function markDirty() {
  state.dirty = true;
  renderHeader();
  renderRaw();
  if (state.view === "preview") renderPreview();
  setStatus("Unsaved changes");
}

function renderHeader() {
  if (!state.loaded) return;
  $("document-kind").textContent = kindLabel(state.loaded.document.kind);
  $("document-path").textContent = state.loaded.path || state.selectedPath;
  const revision = state.loaded.revision || "none";
  $("document-meta").replaceChildren(
    document.createTextNode(`Revision ${revision}`),
    state.dirty ? el("span", "dirty-mark", " · modified") : document.createTextNode("")
  );
}

function renderEditor() {
  elements.empty.hidden = true;
  elements.editor.hidden = false;
  renderHeader();
  renderForm();
  renderPreview();
  renderRaw();
  switchView(state.view);
}

function replaceAtPath(path, value) {
  if (!path.length) {
    state.loaded.document.content = value;
    return;
  }
  let target = state.loaded.document.content;
  for (let index = 0; index < path.length - 1; index += 1) target = target[path[index]];
  target[path[path.length - 1]] = value;
}

function getAtPath(path) {
  let target = state.loaded.document.content;
  path.forEach((segment) => { target = target[segment]; });
  return target;
}

function schemaHint(path) {
  const key = path.at(-1);
  if (key === "channel") return "MIDI channels: 0–15 or the backend's accepted display range";
  if (key === "program" || key === "msb" || key === "lsb" || key === "preset") return "Integer";
  if (key === "schema_version") return "Schema version";
  if (key === "foreground" || key === "background") return "Terminal color name";
  return typeof key === "number" ? `Item ${key + 1}` : "";
}

function renderForm() {
  elements.form.replaceChildren();
  const root = renderValue(state.loaded.document.content, []);
  root.classList.add("root");
  elements.form.append(root);
}

function renderValue(value, path) {
  if (Array.isArray(value)) return renderArray(value, path);
  if (value !== null && typeof value === "object") return renderObject(value, path);
  return renderPrimitive(value, path);
}

function renderObject(value, path) {
  const card = el("section", "object-card");
  const entries = Object.entries(value);
  const toolbar = el("div", "array-toolbar");
  const add = el("button", "mini-button", "+ Add property");
  add.type = "button";
  add.addEventListener("click", async () => {
    const name = await requestText("Property name");
    if (!name || Object.hasOwn(value, name)) return;
    value[name] = defaultObjectProperty(name, path);
    markDirty();
    renderForm();
  });
  toolbar.append(add);
  card.append(toolbar);
  if (entries.length === 0) {
    card.append(el("span", "primitive-null", "Empty object"));
    return card;
  }
  entries.forEach(([key, child]) => {
    const row = el("div", "field-row");
    const label = el("label", "field-label", titleize(key));
    const hint = schemaHint([...path, key]);
    if (hint) label.append(el("span", "field-help", hint));
    const valueNode = renderValue(child, [...path, key]);
    valueNode.classList.add("field-value");
    if (valueNode.matches("input, textarea, select")) {
      const inputId = `field-${path.join("-")}-${key}`.replace(/[^a-zA-Z0-9_-]/g, "-");
      label.htmlFor = inputId;
      valueNode.id = inputId;
    }
    row.append(label, valueNode);
    card.append(row);
  });
  return card;
}

function defaultObjectProperty(name, path) {
  const container = String(path.at(-1) || "");
  if (container === "patches") return { name: "", program: 0, description: "" };
  if (container === "banks") return { name: "", msb: 0, lsb: 0 };
  if (container === "patch_groups") {
    return { group_name: "", program_base: 0, bank_msb: 0, bank_lsb: 0, patch_count: 0, patches: [] };
  }
  if (container === "sections") {
    return { title: { foreground: "white" }, content: { foreground: "white" }, events: { foreground: "white" } };
  }
  if (container === "ui") return {};
  if (name === "foreground" || name === "background") return "white";
  return "";
}

function renderArray(value, path) {
  const card = el("section", "object-card array-card");
  const toolbar = el("div", "array-toolbar");
  toolbar.append(el("span", "array-count", `${value.length} item${value.length === 1 ? "" : "s"}`));
  const add = el("button", "mini-button", "+ Add item");
  add.type = "button";
  add.addEventListener("click", () => {
    const array = getAtPath(path);
    array.push(defaultArrayItem(array, path));
    markDirty();
    renderForm();
  });
  toolbar.append(add);
  card.append(toolbar);
  value.forEach((item, index) => {
    const wrapper = el("div", "array-item");
    wrapper.append(el("span", "array-index", String(index + 1)));
    const actions = el("div", "array-item-actions");
    [
      ["↑", "Move item up", index === 0, () => moveArrayItem(path, index, index - 1)],
      ["↓", "Move item down", index === value.length - 1, () => moveArrayItem(path, index, index + 1)],
      ["×", "Remove item", false, () => removeArrayItem(path, index)],
    ].forEach(([text, label, disabled, action]) => {
      const button = el("button", `mini-button${text === "×" ? " danger" : ""}`, text);
      button.type = "button";
      button.title = label;
      button.setAttribute("aria-label", `${label} ${index + 1}`);
      button.disabled = disabled;
      button.addEventListener("click", action);
      actions.append(button);
    });
    wrapper.append(actions, renderValue(item, [...path, index]));
    card.append(wrapper);
  });
  return card;
}

function defaultArrayItem(array, path) {
  const last = array.at(-1);
  if (last !== undefined) return cloneWithEmptyValues(last);
  const key = String(path.at(-1) || "");
  const templates = {
    entries: { song: "", arrangement: "" },
    arrangements: { id: "", role: "", pages: [] },
    pages: { id: "", sections: [] },
    sections: { type: "lyric_cues", title: "", lines: [] },
    lines: { segments: [] },
    segments: { events: [], lyrics: "" },
    events: { type: "chord", value: "" },
    devices: { id: "", name: "", channel: 1, patches: {} },
    instruments: { id: "", name: "" },
    instrument_patches: { instrument_id: "", device: "", auto_patch: "" },
    effects: { device: "", auto_effect: 1 },
  };
  if (Object.hasOwn(templates, key)) return structuredClone(templates[key]);
  return "";
}

function cloneWithEmptyValues(value) {
  if (Array.isArray(value)) return value.length ? [cloneWithEmptyValues(value[0])] : [];
  if (value !== null && typeof value === "object") {
    return Object.fromEntries(Object.entries(value).map(([key, child]) => [key, emptyFor(child, key)]));
  }
  return emptyFor(value);
}

function emptyFor(value, key = "") {
  if (Array.isArray(value)) return [];
  if (value !== null && typeof value === "object") return Object.fromEntries(
    Object.entries(value).map(([childKey, child]) => [childKey, emptyFor(child, childKey)])
  );
  if (typeof value === "number") return 0;
  if (typeof value === "boolean") return false;
  if (value === null) return null;
  if (key === "type") return String(value);
  return "";
}

function moveArrayItem(path, from, to) {
  const array = getAtPath(path);
  const [item] = array.splice(from, 1);
  array.splice(to, 0, item);
  markDirty();
  renderForm();
}

function removeArrayItem(path, index) {
  const array = getAtPath(path);
  array.splice(index, 1);
  markDirty();
  renderForm();
}

function renderPrimitive(value, path) {
  const currentType = value === null ? "null" : typeof value;
  if (value === null) {
    return el("span", "primitive-null", "null (fixed)");
  }
  if (currentType === "boolean") {
    const wrapper = el("div", "check-row");
    const input = el("input");
    input.type = "checkbox";
    input.checked = value;
    input.className = "field-input";
    input.addEventListener("change", () => {
      replaceAtPath(path, input.checked);
      markDirty();
    });
    wrapper.append(input);
    return wrapper;
  }
  let input;
  const isLong = currentType === "string" && (value.length > 100 || /[\n\r]/.test(value));
  if (isLong) {
    input = el("textarea", "field-input");
    input.rows = Math.min(8, Math.max(3, value.split(/\r?\n/).length + 1));
  } else {
    input = el("input", "field-input");
    input.type = currentType === "number" ? "number" : "text";
    if (currentType === "number") input.step = Number.isInteger(value) ? "1" : "any";
  }
  input.value = String(value);
  input.dataset.originalType = currentType;
  input.addEventListener("input", () => {
    if (currentType === "number") {
      const parsed = Number(input.value);
      if (input.value === "" || !Number.isFinite(parsed)) {
        input.classList.add("invalid");
        input.setAttribute("aria-invalid", "true");
        return;
      }
      input.classList.remove("invalid");
      input.removeAttribute("aria-invalid");
      replaceAtPath(path, parsed);
    } else {
      replaceAtPath(path, input.value);
    }
    markDirty();
  });
  return input;
}

function findLyricCueSections(value, found = []) {
  if (Array.isArray(value)) value.forEach((item) => findLyricCueSections(item, found));
  else if (value && typeof value === "object") {
    if (value.type === "lyric_cues" && Array.isArray(value.lines)) found.push(value);
    Object.values(value).forEach((item) => findLyricCueSections(item, found));
  }
  return found;
}

function eventText(event) {
  if (!event || typeof event !== "object") return "event";
  if (event.type === "chord") return String(event.value || "?");
  if (event.value !== undefined) return `${event.type || "event"}:${event.value}`;
  if (event.type === "midi_patch") return `midi_patch:${event.device || "?"}/${event.patch || "?"}`;
  if (event.type === "effect") return `effect:${event.device || "?"}/${event.preset ?? "?"}`;
  return event.type || "event";
}

function renderPreview() {
  elements.preview.replaceChildren();
  if (!state.loaded) return;
  const preview = el("div", "tui-preview");
  const title = el("div", "tui-title", `┏━ ${state.loaded.document.content.title || state.loaded.path} ━┓`);
  preview.append(title);
  const sections = findLyricCueSections(state.loaded.document.content);
  if (!sections.length) {
    preview.append(el("div", "preview-empty", "No lyric_cues sections in this document."));
  } else {
    sections.forEach((section) => {
      const block = el("section", "tui-section");
      block.append(el("div", "tui-section-title", `── ${section.title || "Lyric cues"} ──`));
      (section.lines || []).forEach((line) => {
        const renderedLine = el("div", "tui-line");
        (line?.segments || []).forEach((segment) => {
          (segment?.events || []).forEach((event) => {
            renderedLine.append(el("span", "tui-event", `[${eventText(event)}] `));
          });
          renderedLine.append(document.createTextNode(String(segment?.lyrics ?? "")));
        });
        block.append(renderedLine);
      });
      preview.append(block);
    });
  }
  elements.preview.append(preview);
}

function renderRaw() {
  if (state.loaded) elements.raw.value = JSON.stringify(state.loaded.document, null, 2);
}

function switchView(view) {
  state.view = view;
  ["form", "preview", "json"].forEach((name) => {
    $(`${name}-view`).hidden = name !== view;
    const tab = $(`${name}-tab`);
    tab.classList.toggle("active", name === view);
    tab.setAttribute("aria-selected", String(name === view));
  });
  if (view === "preview") renderPreview();
  if (view === "json") renderRaw();
}

async function saveDocument() {
  if (!state.loaded) return;
  const invalid = elements.form.querySelector('[aria-invalid="true"]');
  if (invalid) {
    invalid.focus();
    setStatus("Fix invalid numeric fields before saving.", "error");
    return;
  }
  await withBusy("Saving document…", async () => {
    const saved = await apiJson(apiPath(state.selectedPath), {
      method: "PUT",
      body: JSON.stringify({
        expected_revision: state.loaded.revision,
        document: state.loaded.document,
      }),
    });
    if (saved) {
      state.loaded.revision = saved.revision || state.loaded.revision;
      const catalogEntry = state.catalog.find((entry) => entry.path === state.selectedPath);
      if (catalogEntry && saved.revision) {
        catalogEntry.revision = saved.revision;
      } else if (saved.revision) {
        state.catalog.push({
          kind: saved.kind || state.loaded.kind,
          path: state.selectedPath,
          revision: saved.revision,
          bytes: new Blob([state.loaded.yaml || JSON.stringify(state.loaded.document)]).size,
        });
      }
    }
    state.dirty = false;
    renderCatalog();
    renderHeader();
    renderRaw();
    setStatus(`Saved ${state.selectedPath}`, "success");
  });
}

async function validateDocument() {
  if (!state.loaded) return;
  await withBusy("Validating document…", async () => {
    const result = await apiJson("/api/validate", {
      method: "POST",
      body: JSON.stringify({ path: state.selectedPath, document: state.loaded.document }),
    });
    if (result?.valid === false) {
      const errors = result.errors?.map((error) => error.message || String(error)) || [];
      setStatus(errors.length ? errors.join(" · ") : "Document is invalid.", "error");
      return;
    }
    const warnings = result?.warnings?.length || 0;
    setStatus(warnings ? `Valid with ${warnings} warning${warnings === 1 ? "" : "s"}.` : "Document is valid.", "success");
  });
}

async function newDocument() {
  const kind = state.activeKind;
  const defaultNames = {
    song: "songs/new-song.yaml",
    set: "sets/new-set.yaml",
    midi_devices: "midi-devices.yaml",
    patch_bank: "patches/new-bank.yaml",
    theme: "themes/new-theme.yaml",
    settings: "settings.yaml",
  };
  const path = await requestText("Configuration-root-relative document path", defaultNames[kind]);
  if (!path) return;
  const content = await templateFor(kind);
  state.loaded = {
    kind,
    path,
    revision: null,
    document: { kind, content },
    yaml: "",
  };
  state.selectedPath = path;
  state.dirty = true;
  renderEditor();
  renderCatalog();
  setStatus(`Creating ${path}. Complete the fields, validate, then save.`, "success");
}

async function templateFor(kind) {
  const blankSong = {
    schema_version: 1,
    id: "new-song",
    title: "New Song",
    artist: "Unknown",
    arrangements: [{
      id: "main",
      role: "Main",
      pages: [{
        id: "page-1",
        sections: [{
          type: "lyric_cues",
          title: "Verse",
          instruments: [],
          lines: [{ segments: [{ events: [], lyrics: "New lyric line" }] }],
        }],
      }],
      actions: [],
      instruments: [],
      midi: {},
      effects: [],
    }],
  };
  if (kind === "song") return blankSong;
  if (kind === "midi_devices") return { schema_version: 1, devices: [] };
  if (kind === "theme") return { schema_version: 1, ui: {}, sections: {} };
  if (kind === "settings") return { schema_version: 1, midi: { auto_program_change_on_load: false } };
  if (kind === "patch_bank") {
    const midi = await apiJson("/api/documents/midi-devices.yaml").catch(() => null);
    return {
      schema_version: 1,
      bank_info: {
        device_id: midi?.document?.content?.devices?.[0]?.id || "",
        bank_name: "New Bank",
        bank_msb: 0,
        bank_lsb: 0,
        description: "",
      },
      patch_groups: {},
    };
  }
  if (kind === "set") {
    const firstSongPath = state.catalog.find((entry) => entry.kind === "song")?.path;
    const song = firstSongPath ? await apiJson(apiPath(firstSongPath)) : null;
    return {
      schema_version: 1,
      id: "new-set",
      title: "New Set",
      view: {},
      entries: song ? [{
        song: firstSongPath,
        arrangement: song.document.content.arrangements?.[0]?.id || "main",
      }] : [],
    };
  }
  throw new Error(`Cannot create unknown kind ${kind}`);
}

function downloadFilename(response, fallback) {
  const disposition = response.headers.get("content-disposition") || "";
  const match = disposition.match(/filename\*?=(?:UTF-8'')?["']?([^;"']+)/i);
  return match ? decodeURIComponent(match[1]) : fallback;
}

async function download(paths) {
  const response = await api("/api/downloads", {
    method: "POST",
    body: JSON.stringify({ paths }),
  });
  const blob = await response.blob();
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = downloadFilename(response, paths.length === 1
    ? displayName({ path: paths[0] }) + ".yaml"
    : "battlestations-config.zip");
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

async function checkHealth() {
  const indicator = $("health-indicator");
  indicator.className = "health-indicator";
  indicator.textContent = "Checking…";
  try {
    const health = await apiJson("/api/health");
    indicator.className = "health-indicator ok";
    indicator.textContent = health?.status || "API online";
  } catch (error) {
    indicator.className = "health-indicator bad";
    indicator.textContent = "API unavailable";
    setStatus(error.message, "error");
  }
}

$("save-token").addEventListener("click", () => {
  const token = elements.token.value.trim();
  if (token) sessionStorage.setItem(TOKEN_KEY, token);
  else sessionStorage.removeItem(TOKEN_KEY);
  setStatus(token ? "Token saved for this tab." : "Token cleared.", "success");
  checkHealth();
  refreshCatalog();
});

$("clear-token").addEventListener("click", () => {
  sessionStorage.removeItem(TOKEN_KEY);
  elements.token.value = "";
  setStatus("Token cleared.", "success");
});

$("refresh-button").addEventListener("click", refreshCatalog);
$("new-document").addEventListener("click", () => withBusy("Preparing new document…", newDocument));
elements.search.addEventListener("input", renderCatalog);
$("save-button").addEventListener("click", saveDocument);
$("validate-button").addEventListener("click", validateDocument);
$("health-button").addEventListener("click", checkHealth);
$("download-selected").addEventListener("click", () => {
  if (state.selectedPath) withBusy("Preparing download…", async () => {
    await download([state.selectedPath]);
    setStatus(`Downloaded ${state.selectedPath}`, "success");
  });
});
$("download-all").addEventListener("click", () => withBusy("Preparing archive…", async () => {
  const paths = state.catalog.map((entry) => entry.path);
  if (!paths.length) throw new Error("No documents are available to download.");
  await download(paths);
  setStatus(`Downloaded ${paths.length} documents`, "success");
}));
$("clear-status").addEventListener("click", () => setStatus("Ready"));
document.querySelectorAll(".tab").forEach((tab) =>
  tab.addEventListener("click", () => switchView(tab.dataset.view))
);
window.addEventListener("beforeunload", (event) => {
  if (state.dirty) {
    event.preventDefault();
    event.returnValue = "";
  }
});

elements.token.value = getToken();
renderNav();
renderCatalog();
refreshCatalog();
checkHealth();
