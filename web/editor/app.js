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
  history: [],
  future: [],
  lyricSelection: null,
  lyricTextSnapshot: null,
  songSelection: null,
  setSongChoices: null,
  setSongLoading: false,
  midiBankChoices: null,
  midiDeviceFile: null,
  midiBankLoading: false,
  patchGroupSelections: {},
  aiJobId: null,
  aiPollTimer: null,
  aiDraft: null,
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

function requestEvent(existing = null, allowDelete = false) {
  const dialog = $("event-dialog");
  const type = $("event-type");
  const fields = $("event-fields");
  const deleteButton = $("event-dialog-delete");
  type.value = existing?.type || "chord";
  deleteButton.hidden = !allowDelete;
  const renderFields = () => {
    fields.replaceChildren();
    const definitions = {
      chord: [["value", "Chord", "Em"]],
      sample: [["value", "Sample ID", "intro-hit"]],
      cue: [["value", "Cue", "Watch drummer"]],
      midi_patch: [["device", "Device ID", "roland-rd700"], ["patch", "Patch ID", "strings"]],
      effect: [["device", "Device ID", "rp360x"], ["preset", "Preset", "1"]],
    }[type.value];
    for (const [name, label, placeholder] of definitions) {
      const wrapper = el("div", "event-field");
      const fieldLabel = el("label", "", label);
      fieldLabel.htmlFor = `event-${name}`;
      const input = el("input");
      input.id = `event-${name}`;
      input.name = name;
      input.placeholder = placeholder;
      input.value = existing?.[name] ?? (name === "preset" ? 1 : "");
      if (name === "preset") {
        input.type = "number";
        input.min = "1";
        input.max = "255";
      }
      wrapper.append(fieldLabel, input);
      fields.append(wrapper);
    }
  };
  type.addEventListener("change", renderFields);
  renderFields();
  return new Promise((resolve) => {
    const cleanup = () => {
      $("event-dialog-form").removeEventListener("submit", submit);
      $("event-dialog-cancel").removeEventListener("click", cancel);
      deleteButton.removeEventListener("click", remove);
      type.removeEventListener("change", renderFields);
      dialog.removeEventListener("cancel", cancelEvent);
    };
    const submit = (formEvent) => {
      formEvent.preventDefault();
      const event = { type: type.value };
      for (const input of fields.querySelectorAll("input")) {
        if (!input.value.trim()) {
          setStatus(`${input.previousElementSibling.textContent} is required.`, "error");
          input.focus();
          return;
        }
        event[input.name] = input.type === "number" ? Number(input.value) : input.value.trim();
      }
      cleanup();
      dialog.close();
      resolve(event);
    };
    const remove = () => {
      cleanup();
      dialog.close();
      resolve(false);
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
    $("event-dialog-form").addEventListener("submit", submit);
    $("event-dialog-cancel").addEventListener("click", cancel);
    deleteButton.addEventListener("click", remove);
    dialog.addEventListener("cancel", cancelEvent);
    dialog.showModal();
    requestAnimationFrame(() => fields.querySelector("input")?.focus());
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
  ["save-button", "validate-button", "download-selected", "download-all", "refresh-button", "new-document", "ai-button", "backup-button"].forEach((id) => {
    $(id).disabled = busy;
  });
  if (!busy) elements.editor.setAttribute("aria-busy", "false");
  else elements.editor.setAttribute("aria-busy", "true");
  updateHistoryButtons();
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
    state.setSongChoices = null;
    state.midiBankChoices = null;
    state.midiDeviceFile = null;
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
    resetHistory();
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

function snapshotDocument() {
  return structuredClone(state.loaded?.document);
}

function resetHistory() {
  state.history = [];
  state.future = [];
  state.lyricSelection = null;
  state.lyricTextSnapshot = null;
  state.songSelection = null;
  updateHistoryButtons();
}

function recordHistory() {
  if (!state.loaded) return;
  state.history.push(snapshotDocument());
  if (state.history.length > 100) state.history.shift();
  state.future = [];
  updateHistoryButtons();
}

function mutateDocument(operation) {
  recordHistory();
  operation();
  markDirty();
}

function updateHistoryButtons() {
  $("undo-button").disabled = !state.history.length || state.busy;
  $("redo-button").disabled = !state.future.length || state.busy;
}

function undoDocument() {
  if (!state.history.length) return;
  state.future.push(snapshotDocument());
  state.loaded.document = state.history.pop();
  state.dirty = true;
  renderEditor();
  updateHistoryButtons();
  setStatus("Undid lyric edit.");
}

function redoDocument() {
  if (!state.future.length) return;
  state.history.push(snapshotDocument());
  state.loaded.document = state.future.pop();
  state.dirty = true;
  renderEditor();
  updateHistoryButtons();
  setStatus("Redid lyric edit.");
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
  if (state.loaded?.document?.kind === "song") {
    elements.form.append(renderSongWorkspace());
    loadMidiBankChoices();
    return;
  }
  if (state.loaded?.document?.kind === "set") {
    elements.form.append(renderSetWorkspace());
    loadSetSongChoices();
    return;
  }
  if (state.loaded?.document?.kind === "midi_devices") {
    elements.form.append(renderMidiWorkspace());
    loadMidiBankChoices();
    return;
  }
  const root = renderValue(state.loaded.document.content, []);
  root.classList.add("root");
  elements.form.append(root);
}

async function loadSetSongChoices() {
  if (state.setSongChoices || state.setSongLoading) return;
  state.setSongLoading = true;
  const expectedSetPath = state.selectedPath;
  try {
    const paths = state.catalog.filter((entry) => entry.kind === "song").map((entry) => entry.path);
    const songs = await Promise.all(paths.map(async (path) => {
      const loaded = await apiJson(apiPath(path));
      return { path, song: loaded.document.content };
    }));
    state.setSongChoices = songs;
  } catch (error) {
    setStatus(`Could not load set song choices: ${error.message}`, "error");
    state.setSongChoices = [];
  } finally {
    state.setSongLoading = false;
    if (state.selectedPath === expectedSetPath && state.loaded?.document?.kind === "set") {
      renderForm();
    }
  }
}

async function loadMidiBankChoices() {
  if ((state.midiBankChoices && state.midiDeviceFile) || state.midiBankLoading) return;
  state.midiBankLoading = true;
  const expectedPath = state.selectedPath;
  try {
    const paths = state.catalog.filter((entry) => entry.kind === "patch_bank").map((entry) => entry.path);
    const midiEntry = state.catalog.find((entry) => entry.path === "midi-devices.yaml");
    if (midiEntry) {
      const midi = await apiJson(apiPath(midiEntry.path));
      state.midiDeviceFile = midi.document.content;
    } else {
      state.midiDeviceFile = { devices: [] };
    }
    state.midiBankChoices = await Promise.all(paths.map(async (path) => {
      const loaded = await apiJson(apiPath(path));
      return { path, bank: loaded.document.content };
    }));
  } catch (error) {
    setStatus(`Could not load patch banks: ${error.message}`, "error");
    state.midiBankChoices = [];
  } finally {
    state.midiBankLoading = false;
    if (state.selectedPath === expectedPath &&
        ["midi_devices", "song"].includes(state.loaded?.document?.kind)) {
      renderForm();
    }
  }
}

function renderMidiWorkspace() {
  const file = state.loaded.document.content;
  file.devices ||= [];
  const workspace = el("div", "midi-workspace");
  const toolbar = el("div", "midi-workspace-toolbar");
  toolbar.append(
    el("div", "", ""),
    (() => {
      const add = el("button", "button primary", "+ MIDI instrument");
      add.type = "button";
      add.addEventListener("click", () => mutateDocument(() => {
        const id = nextDeviceId(file.devices);
        file.devices.push({
          id,
          name: "New Instrument",
          channel: 1,
          patch_bank_file: null,
          patches: {},
          banks: {},
        });
        renderEditor();
      }));
      return add;
    })()
  );
  workspace.append(toolbar);
  const grid = el("div", "midi-card-grid");
  file.devices.forEach((device, index) => grid.append(renderMidiDeviceCard(device, index)));
  if (!file.devices.length) grid.append(el("p", "preview-empty", "Add a MIDI instrument to begin."));
  workspace.append(grid);
  return workspace;
}

function nextDeviceId(devices) {
  let number = devices.length + 1;
  while (devices.some((device) => device.id === `instrument-${number}`)) number += 1;
  return `instrument-${number}`;
}

function renderMidiDeviceCard(device, index) {
  const card = el("article", "midi-device-card");
  const header = el("div", "midi-device-header");
  const identity = el("div", "midi-device-identity");
  const name = el("input", "midi-device-name");
  name.value = device.name || "";
  name.placeholder = "Instrument name";
  name.setAttribute("aria-label", "MIDI instrument name");
  name.addEventListener("input", () => {
    device.name = name.value;
    markDirty();
  });
  const id = el("input", "midi-device-id");
  id.value = device.id || "";
  id.placeholder = "device-id";
  id.setAttribute("aria-label", "MIDI device ID");
  id.addEventListener("input", () => {
    device.id = id.value;
    markDirty();
  });
  identity.append(name, id);
  const remove = el("button", "button ghost danger", "Delete");
  remove.type = "button";
  remove.addEventListener("click", () => {
    if (!window.confirm(`Delete MIDI instrument "${device.name || device.id}"?`)) return;
    mutateDocument(() => {
      state.loaded.document.content.devices.splice(index, 1);
      renderEditor();
    });
  });
  header.append(identity, remove);
  card.append(header);

  const controls = el("div", "midi-device-controls");
  const channelField = el("label", "midi-control-field", "MIDI channel");
  const channel = el("input");
  channel.type = "number";
  channel.min = "1";
  channel.max = "16";
  channel.value = String(device.channel ?? 1);
  channel.addEventListener("input", () => {
    const value = Number(channel.value);
    if (value < 1 || value > 16 || !Number.isInteger(value)) {
      channel.setAttribute("aria-invalid", "true");
      return;
    }
    channel.removeAttribute("aria-invalid");
    device.channel = value;
    markDirty();
  });
  channelField.append(channel);
  const bankField = el("label", "midi-control-field", "Patch bank");
  const bankSelect = el("select");
  const matchingBanks = (state.midiBankChoices || []).filter(
    (choice) => choice.bank.bank_info?.device_id === device.id
  );
  const none = el("option", "", "No imported patch bank");
  none.value = "";
  bankSelect.append(none);
  matchingBanks.forEach((choice) => {
    const option = el("option", "", `${choice.bank.bank_info.bank_name} · ${choice.path}`);
    option.value = choice.path;
    bankSelect.append(option);
  });
  bankSelect.value = device.patch_bank_file || "";
  bankSelect.disabled = state.midiBankLoading;
  bankSelect.addEventListener("change", () => {
    if (bankSelect.value) device.patch_bank_file = bankSelect.value;
    else delete device.patch_bank_file;
    markDirty();
    renderEditor();
  });
  bankField.append(bankSelect);
  controls.append(channelField, bankField);
  card.append(controls);

  if (state.midiBankLoading) {
    card.append(el("p", "helper-text", "Loading matching patch banks…"));
  } else if (!matchingBanks.length) {
    card.append(el("p", "helper-text", "No patch bank exists for this device ID."));
  } else {
    const selected = matchingBanks.find((choice) => choice.path === device.patch_bank_file);
    if (selected) card.append(renderImportedPatchBank(selected.bank));
  }

  const patches = el("section", "midi-inline-patches");
  const patchesHeading = el("div", "set-panel-heading");
  patchesHeading.append(el("h3", "", "Inline patches"));
  const addPatch = el("button", "mini-button", "+ Patch");
  addPatch.type = "button";
  addPatch.addEventListener("click", () => addInlinePatch(device));
  patchesHeading.append(addPatch);
  patches.append(patchesHeading);
  Object.entries(device.patches || {}).forEach(([patchId, patch]) => {
    const row = el("div", "midi-patch-card");
    const rowHeading = el("div", "midi-patch-heading");
    rowHeading.append(el("strong", "", patchId));
    const removePatch = el("button", "mini-button danger", "×");
    removePatch.type = "button";
    removePatch.addEventListener("click", () => mutateDocument(() => {
      delete device.patches[patchId];
      renderEditor();
    }));
    rowHeading.append(removePatch);
    row.append(rowHeading, renderMidiPatchFields(patch));
    patches.append(row);
  });
  card.append(patches);
  return card;
}

function renderMidiPatchFields(patch) {
  const fields = el("div", "midi-patch-fields");
  const addText = (key, label) => {
    const field = el("label", "midi-control-field", label);
    const input = el("input");
    input.value = patch[key] ?? "";
    input.addEventListener("input", () => {
      patch[key] = input.value;
      markDirty();
    });
    field.append(input);
    fields.append(field);
  };
  addText("name", "Display name");
  addText("description", "Description");

  const addNumber = (key, label, optional = false) => {
    const field = el("label", "midi-control-field", label);
    const input = el("input");
    input.type = "number";
    input.min = "0";
    input.max = "127";
    input.value = patch[key] ?? "";
    input.placeholder = optional ? "Not set" : "0";
    input.addEventListener("input", () => {
      if (input.value === "" && optional) {
        patch[key] = null;
        input.removeAttribute("aria-invalid");
      } else {
        const value = Number(input.value);
        if (!Number.isInteger(value) || value < 0 || value > 127) {
          input.setAttribute("aria-invalid", "true");
          return;
        }
        input.removeAttribute("aria-invalid");
        patch[key] = value;
      }
      markDirty();
    });
    field.append(input);
    fields.append(field);
  };
  addNumber("program", "Program");
  addNumber("bank_msb", "Bank MSB", true);
  addNumber("bank_lsb", "Bank LSB", true);
  return fields;
}

function renderImportedPatchBank(bank) {
  const details = el("details", "imported-patch-bank");
  const patchCount = Object.values(bank.patch_groups || {}).reduce(
    (count, group) => count + (group.patches?.length || 0),
    0
  );
  details.append(el(
    "summary",
    "",
    `${bank.bank_info.bank_name} · ${patchCount} imported patches`
  ));
  Object.entries(bank.patch_groups || {}).forEach(([groupId, group]) => {
    const groupNode = el("div", "imported-patch-group");
    groupNode.append(el(
      "strong",
      "",
      `${group.group_name || groupId} (${group.patches?.length || 0})`
    ));
    const names = el("span", "document-meta", (group.patches || []).map((patch) =>
      `${patch.id}: ${patch.name}`
    ).join(" · "));
    groupNode.append(names);
    details.append(groupNode);
  });
  return details;
}

async function addInlinePatch(device) {
  const patchId = await requestText("Patch ID", "new-patch");
  if (!patchId) return;
  if (device.patches?.[patchId]) {
    setStatus(`Patch ID ${patchId} already exists on this device.`, "error");
    return;
  }
  mutateDocument(() => {
    device.patches ||= {};
    device.patches[patchId] = {
      name: titleize(patchId),
      program: 0,
      bank_msb: null,
      bank_lsb: null,
      description: "",
    };
    renderEditor();
  });
}

function renderSetWorkspace() {
  const set = state.loaded.document.content;
  const workspace = el("div", "set-workspace");
  const metadata = el("section", "object-card set-metadata");
  const metadataHeading = el("div", "set-panel-heading");
  metadataHeading.append(
    el("div", "eyebrow", "SET DETAILS"),
    el("span", "set-entry-count", `${set.entries?.length || 0} performance${set.entries?.length === 1 ? "" : "s"}`)
  );
  metadata.append(metadataHeading);
  ["id", "title"].forEach((key) => {
    const row = el("div", "field-row");
    const label = el("label", "field-label", titleize(key));
    const input = renderPrimitive(set[key], [key]);
    input.classList.add("field-value");
    row.append(label, input);
    metadata.append(row);
  });
  const display = el("details", "set-display-settings");
  display.append(el("summary", "", "Display settings"));
  display.append(renderValue(set.view ||= {}, ["view"]));
  metadata.append(display);

  const listPanel = el("section", "set-list-panel");
  const listHeading = el("div", "set-panel-heading");
  listHeading.append(
    el("h2", "", "Performance order"),
    el("span", "helper-text", "Drag to reorder")
  );
  listPanel.append(listHeading);
  const list = el("div", "set-list");
  (set.entries || []).forEach((entry, index) => {
    list.append(renderSetEntry(entry, index));
  });
  if (!set.entries?.length) list.append(el("p", "preview-empty", "Add a song arrangement to this set."));
  listPanel.append(list);

  workspace.append(metadata, listPanel, renderSetPicker());
  return workspace;
}

function resolveSetEntry(entry) {
  const songChoice = state.setSongChoices?.find((choice) => choice.path === entry.song);
  const song = songChoice?.song;
  const arrangement = song?.arrangements?.find((candidate) => candidate.id === entry.arrangement);
  return {
    song,
    arrangement,
    title: song?.title || entry.song,
    artist: song?.artist || "",
    role: arrangement?.role || entry.arrangement,
  };
}

function renderSetEntry(entry, index) {
  const resolved = resolveSetEntry(entry);
  const card = el("article", "set-entry-card");
  card.draggable = true;
  card.addEventListener("dragstart", (event) => {
    event.dataTransfer.effectAllowed = "move";
    event.dataTransfer.setData("application/x-battlestations-set-entry", String(index));
    card.classList.add("dragging");
  });
  card.addEventListener("dragend", () => {
    card.classList.remove("dragging");
    document.querySelectorAll(".set-entry-card.drop-target").forEach((node) => node.classList.remove("drop-target"));
  });
  card.addEventListener("dragover", (event) => {
    if (!event.dataTransfer.types.includes("application/x-battlestations-set-entry")) return;
    event.preventDefault();
    card.classList.add("drop-target");
  });
  card.addEventListener("dragleave", () => card.classList.remove("drop-target"));
  card.addEventListener("drop", (event) => {
    event.preventDefault();
    card.classList.remove("drop-target");
    const source = Number(event.dataTransfer.getData("application/x-battlestations-set-entry"));
    moveSetEntry(source, index);
  });

  const handle = el("span", "set-drag-handle", "⋮⋮");
  handle.title = "Drag to reorder";
  const number = el("span", "set-entry-number", String(index + 1));
  const details = el("div", "set-entry-details");
  details.append(
    el("strong", "set-entry-title", resolved.title),
    el("span", "set-entry-subtitle", [resolved.artist, resolved.role].filter(Boolean).join(" · "))
  );
  const instruments = el("div", "set-entry-instruments");
  (resolved.arrangement?.instruments || []).forEach((instrument) => {
    const badge = el("span", "instrument-badge");
    badge.append(instrumentSwatch(instrument.color), document.createTextNode(instrument.name || instrument.id));
    instruments.append(badge);
  });
  details.append(instruments);
  const actions = el("div", "set-entry-actions");
  const up = el("button", "mini-button", "↑");
  up.type = "button";
  up.disabled = index === 0;
  up.title = "Move earlier";
  up.addEventListener("click", () => moveSetEntry(index, index - 1));
  const down = el("button", "mini-button", "↓");
  down.type = "button";
  down.disabled = index + 1 === state.loaded.document.content.entries.length;
  down.title = "Move later";
  down.addEventListener("click", () => moveSetEntry(index, index + 1));
  const remove = el("button", "mini-button danger", "Remove");
  remove.type = "button";
  remove.addEventListener("click", () => {
    if (!window.confirm(`Remove ${resolved.title} / ${resolved.role} from this set?`)) return;
    mutateDocument(() => {
      state.loaded.document.content.entries.splice(index, 1);
      renderEditor();
    });
  });
  actions.append(up, down, remove);
  card.append(handle, number, details, actions);
  return card;
}

function moveSetEntry(sourceIndex, targetIndex) {
  const entries = state.loaded.document.content.entries;
  if (sourceIndex === targetIndex || sourceIndex < 0 || targetIndex < 0 || targetIndex >= entries.length) return;
  mutateDocument(() => {
    const [entry] = entries.splice(sourceIndex, 1);
    entries.splice(sourceIndex < targetIndex ? targetIndex : targetIndex, 0, entry);
    renderEditor();
  });
}

function renderSetPicker() {
  const panel = el("section", "set-picker");
  const heading = el("div", "set-panel-heading");
  heading.append(el("h2", "", "Add arrangement"), el("span", "helper-text", "Search songs or roles"));
  const search = el("input", "set-picker-search");
  search.type = "search";
  search.placeholder = "Song, artist, path, or arrangement";
  const results = el("div", "set-picker-results");
  const renderResults = () => {
    results.replaceChildren();
    if (state.setSongLoading) {
      results.append(el("p", "helper-text", "Loading song arrangements…"));
      return;
    }
    const query = search.value.trim().toLowerCase();
    const choices = (state.setSongChoices || []).flatMap((choice) =>
      (choice.song.arrangements || []).map((arrangement) => ({ ...choice, arrangement }))
    ).filter((choice) =>
      !query
      || `${choice.song.title} ${choice.song.artist} ${choice.path} ${choice.arrangement.role} ${choice.arrangement.id}`.toLowerCase().includes(query)
    );
    if (!choices.length) {
      results.append(el("p", "helper-text", "No matching song arrangements."));
      return;
    }
    choices.forEach((choice) => {
      const row = el("article", "set-picker-result");
      const detail = el("div", "set-picker-result-detail");
      detail.append(
        el("strong", "", choice.song.title),
        el("span", "set-entry-subtitle", `${choice.song.artist || "Unknown artist"} · ${choice.arrangement.role || choice.arrangement.id}`)
      );
      const add = el("button", "mini-button primary", "Add");
      add.type = "button";
      add.addEventListener("click", () => mutateDocument(() => {
        state.loaded.document.content.entries.push({
          song: choice.path,
          arrangement: choice.arrangement.id,
        });
        renderEditor();
      }));
      row.append(detail, add);
      results.append(row);
    });
  };
  search.addEventListener("input", renderResults);
  panel.append(heading, search, results);
  renderResults();
  return panel;
}

function pathLabel(path) {
  return path.map((part) => typeof part === "number" ? `[${part}]` : part).join(".");
}

function songSelectionExists(song) {
  if (!state.songSelection) return false;
  if (state.songSelection.path[0] === "__all_sections__") return Boolean(song);
  if (!state.songSelection.path.length) return Boolean(song);
  try {
    return getAtPath(state.songSelection.path) !== undefined;
  } catch {
    return false;
  }
}

function defaultSongSelection(song) {
  const section = song.arrangements?.[0]?.pages?.[0]?.sections?.[0];
  if (section) {
    return {
      label: section.title || "Section",
      path: ["arrangements", 0, "pages", 0, "sections", 0],
    };
  }
  const orphan = song.arrangements?.[0]?.unassigned_sections?.[0];
  if (orphan) {
    return {
      label: orphan.title || "Section",
      path: ["arrangements", 0, "unassigned_sections", 0],
    };
  }
  return { label: "Song details", path: [] };
}

function selectSongNode(label, path) {
  commitFocusedLyricText();
  state.songSelection = { label, path: [...path] };
  renderForm();
}

function renderSongWorkspace() {
  const song = state.loaded.document.content;
  if (!songSelectionExists(song)) state.songSelection = defaultSongSelection(song);
  const workspace = el("div", "song-workspace");
  const outline = renderSongOutline(song);
  const detail = el("section", "song-detail");
  const selectedPath = state.songSelection.path;
  const allSectionsSelected = selectedPath[0] === "__all_sections__";
  const selected = selectedPath.length && !allSectionsSelected ? getAtPath(selectedPath) : song;
  const heading = el("div", "song-detail-heading");
  heading.append(
    el("p", "eyebrow", "SELECTED"),
    el("h3", "", state.songSelection.label)
  );
  detail.append(heading);

  if (allSectionsSelected) {
    detail.append(renderAllSongSections(song));
  } else if (!selectedPath.length) {
    detail.append(renderObjectFields(song, [], new Set(["arrangements"]), "Song details"));
  } else if (selected?.pages && selectedPath.length === 2 && selectedPath[0] === "arrangements") {
    detail.append(renderArrangementEditor(selected, selectedPath));
  } else if (selected?.sections && selectedPath.at(-2) === "pages") {
    detail.append(renderObjectFields(selected, selectedPath, new Set(["sections"]), "Page"));
    detail.append(renderCompactListSummary("Sections", selected.sections.map((section) => section.title || titleize(section.type))));
  } else if (selected?.type && isSectionPath(selectedPath)) {
    const section = renderValue(selected, selectedPath);
    section.classList.add("selected-section");
    detail.append(section);
  } else {
    detail.append(renderValue(selected, selectedPath));
  }
  workspace.append(outline, detail);
  return workspace;
}

function renderSongOutline(song) {
  const outline = el("nav", "song-outline");
  outline.setAttribute("aria-label", "Song structure");
  const heading = el("div", "song-outline-heading");
  heading.append(el("p", "eyebrow", "SONG"), el("strong", "", song.title || "Untitled"));
  outline.append(heading);

  const allSections = el(
    "button",
    `outline-button song-outline-root${state.songSelection?.path?.[0] === "__all_sections__" ? " active" : ""}`,
    "All sections"
  );
  allSections.type = "button";
  allSections.addEventListener("click", () => {
    state.songSelection = { label: "All sections", path: ["__all_sections__"] };
    renderForm();
  });
  outline.append(allSections);
  outlineButton(outline, "Song details", [], "song-outline-root");
  const addArrangement = el("button", "outline-button outline-add-arrangement", "+ Arrangement");
  addArrangement.type = "button";
  addArrangement.addEventListener("click", () => addSongArrangement(song));
  outline.append(addArrangement);
  const arrangements = song.arrangements || [];
  arrangements.forEach((arrangement, arrangementIndex) => {
    arrangement.unassigned_sections ||= [];
    const arrangementPath = ["arrangements", arrangementIndex];
    const arrangementGroup = el("div", "outline-group");
    const arrangementHeading = el("div", "outline-group-heading");
    outlineButton(arrangementHeading, arrangement.role || arrangement.id || "Arrangement", arrangementPath, "outline-arrangement");
    const addPage = el("button", "outline-add", "+");
    addPage.type = "button";
    addPage.title = "Add page";
    addPage.addEventListener("click", () => mutateDocument(() => {
      arrangement.pages.push({
        id: nextPageId(arrangement.pages),
        sections: [],
      });
      state.songSelection = { label: `Page ${arrangement.pages.length}`, path: [...arrangementPath, "pages", arrangement.pages.length - 1] };
      renderEditor();
    }));
    arrangementHeading.append(addPage);
    arrangementGroup.append(arrangementHeading);
    arrangement.pages?.forEach((page, pageIndex) => {
      const pagePath = [...arrangementPath, "pages", pageIndex];
      const pageRow = el("div", "outline-page-row");
      const pageButton = outlineButton(pageRow, page.id || `Page ${pageIndex + 1}`, pagePath, "outline-page");
      makeSectionDropTarget(pageButton, [...pagePath, "sections"], page.sections.length);
      const deletePage = el("button", "outline-delete", "×");
      deletePage.type = "button";
      deletePage.title = `Delete ${page.id || `page ${pageIndex + 1}`}`;
      deletePage.setAttribute("aria-label", `Delete ${page.id || `page ${pageIndex + 1}`}`);
      deletePage.addEventListener("click", () => deletePageFromArrangement(arrangement, pageIndex, arrangementPath));
      pageRow.append(deletePage);
      arrangementGroup.append(pageRow);
      page.sections?.forEach((section, sectionIndex) => {
        const label = section.title || titleize(section.type || "section");
        const button = outlineButton(
          arrangementGroup,
          label,
          [...pagePath, "sections", sectionIndex],
          `outline-section ${section.type || ""}`
        );
        makeSectionDraggable(button, [...pagePath, "sections"], sectionIndex);
        makeSectionDropTarget(button, [...pagePath, "sections"], sectionIndex);
        button.prepend(el("span", "outline-section-marker", section.type === "lyric_cues" ? "♪" : "·"));
      });
    });
    const orphanPath = [...arrangementPath, "unassigned_sections"];
    const orphanGroup = el("div", "outline-orphanage");
    const orphanHeader = el("button", "outline-button outline-orphanage-title", "Section orphanage");
    orphanHeader.type = "button";
    orphanHeader.append(el("span", "outline-count", String(arrangement.unassigned_sections.length)));
    makeSectionDropTarget(orphanHeader, orphanPath, arrangement.unassigned_sections.length);
    orphanGroup.append(orphanHeader);
    arrangement.unassigned_sections.forEach((section, sectionIndex) => {
      const label = section.title || titleize(section.type || "section");
      const button = outlineButton(
        orphanGroup,
        label,
        [...orphanPath, sectionIndex],
        `outline-section outline-orphan ${section.type || ""}`
      );
      makeSectionDraggable(button, orphanPath, sectionIndex);
      makeSectionDropTarget(button, orphanPath, sectionIndex);
      button.prepend(el("span", "outline-section-marker", "◇"));
    });
    arrangementGroup.append(orphanGroup);
    outline.append(arrangementGroup);
  });
  return outline;
}

async function addSongArrangement(song) {
  const role = await requestText("Arrangement role", "New arrangement");
  if (!role) return;
  const defaultId = role.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "arrangement";
  let id = await requestText("Arrangement ID", defaultId);
  if (!id) return;
  if (song.arrangements.some((arrangement) => arrangement.id === id)) {
    setStatus(`Arrangement ID ${id} already exists.`, "error");
    return;
  }
  mutateDocument(() => {
    song.arrangements.push({
      id,
      role,
      pages: [{ id: "page-1", sections: [] }],
      actions: [],
      unassigned_sections: [],
      instruments: [],
      midi: {},
      effects: [],
    });
    state.songSelection = {
      label: role,
      path: ["arrangements", song.arrangements.length - 1],
    };
    renderEditor();
  });
}

function nextPageId(pages) {
  let number = pages.length + 1;
  while (pages.some((page) => page.id === `page-${number}`)) number += 1;
  return `page-${number}`;
}

function isSectionPath(path) {
  return path.includes("sections") || path.includes("unassigned_sections");
}

function deletePageFromArrangement(arrangement, pageIndex, arrangementPath) {
  if (arrangement.pages.length <= 1) {
    setStatus("An arrangement must retain at least one page.", "error");
    return;
  }
  const page = arrangement.pages[pageIndex];
  const count = page.sections.length;
  const prompt = count
    ? `Delete page "${page.id}" and move ${count} section${count === 1 ? "" : "s"} to the orphanage?`
    : `Delete empty page "${page.id}"?`;
  if (!window.confirm(prompt)) return;
  mutateDocument(() => {
    arrangement.unassigned_sections ||= [];
    arrangement.unassigned_sections.push(...page.sections);
    arrangement.pages.splice(pageIndex, 1);
    const nextIndex = Math.min(pageIndex, arrangement.pages.length - 1);
    state.songSelection = {
      label: arrangement.pages[nextIndex].id || `Page ${nextIndex + 1}`,
      path: [...arrangementPath, "pages", nextIndex],
    };
    renderEditor();
  });
}

function makeSectionDraggable(button, containerPath, index) {
  button.draggable = true;
  button.addEventListener("dragstart", (event) => {
    event.dataTransfer.effectAllowed = "move";
    event.dataTransfer.setData("application/x-battlestations-section", JSON.stringify({
      containerPath,
      index,
    }));
    button.classList.add("dragging");
  });
  button.addEventListener("dragend", () => {
    button.classList.remove("dragging");
    document.querySelectorAll(".drop-target").forEach((node) => node.classList.remove("drop-target"));
  });
}

function makeSectionDropTarget(node, targetPath, targetIndex) {
  node.addEventListener("dragover", (event) => {
    if (!event.dataTransfer.types.includes("application/x-battlestations-section")) return;
    event.preventDefault();
    event.dataTransfer.dropEffect = "move";
    node.classList.add("drop-target");
  });
  node.addEventListener("dragleave", () => node.classList.remove("drop-target"));
  node.addEventListener("drop", (event) => {
    event.preventDefault();
    node.classList.remove("drop-target");
    let payload;
    try {
      payload = JSON.parse(event.dataTransfer.getData("application/x-battlestations-section"));
    } catch {
      return;
    }
    moveSection(payload, targetPath, targetIndex);
  });
}

function moveSection(payload, targetPath, targetIndex) {
  const sourcePath = payload.containerPath;
  if (!Array.isArray(sourcePath) || sourcePath[0] !== "arrangements" || sourcePath[1] !== targetPath[1]) {
    setStatus("Sections can only be moved within the same arrangement.", "error");
    return;
  }
  const source = getAtPath(sourcePath);
  const target = getAtPath(targetPath);
  if (!Array.isArray(source) || !Array.isArray(target) || !source[payload.index]) return;
  mutateDocument(() => {
    const [section] = source.splice(payload.index, 1);
    let insertionIndex = Math.max(0, Math.min(targetIndex, target.length));
    if (source === target && payload.index < insertionIndex) insertionIndex -= 1;
    target.splice(insertionIndex, 0, section);
    const nextPath = [...targetPath, insertionIndex];
    state.songSelection = {
      label: section.title || titleize(section.type || "section"),
      path: nextPath,
    };
    renderEditor();
  });
}

function outlineButton(parent, label, path, className) {
  const button = el("button", `outline-button ${className}${pathLabel(path) === pathLabel(state.songSelection?.path || []) ? " active" : ""}`, label);
  button.type = "button";
  button.addEventListener("click", () => selectSongNode(label, path));
  parent.append(button);
  return button;
}

function renderAllSongSections(song) {
  const stack = el("div", "all-sections-stack");
  let sectionCount = 0;
  (song.arrangements || []).forEach((arrangement, arrangementIndex) => {
    (arrangement.pages || []).forEach((page, pageIndex) => {
      (page.sections || []).forEach((section, sectionIndex) => {
        sectionCount += 1;
        const wrapper = el("section", "stacked-section");
        const context = el("div", "stacked-section-context");
        context.append(
          el("span", "stacked-section-arrangement", arrangement.role || arrangement.id),
          el("span", "stacked-section-separator", " / "),
          el("span", "stacked-section-page", page.id || `Page ${pageIndex + 1}`)
        );
        const path = [
          "arrangements",
          arrangementIndex,
          "pages",
          pageIndex,
          "sections",
          sectionIndex,
        ];
        const jump = el("button", "mini-button", "Focus");
        jump.type = "button";
        jump.addEventListener("click", () => selectSongNode(
          section.title || titleize(section.type),
          path
        ));
        context.append(jump);
        const sectionEditor = renderValue(section, path);
        sectionEditor.classList.add("stacked-section-editor");
        wrapper.append(context, sectionEditor);
        stack.append(wrapper);
      });
    });
    (arrangement.unassigned_sections || []).forEach((section, sectionIndex) => {
      sectionCount += 1;
      const wrapper = el("section", "stacked-section");
      const context = el("div", "stacked-section-context");
      context.append(
        el("span", "stacked-section-arrangement", arrangement.role || arrangement.id),
        el("span", "stacked-section-separator", " / "),
        el("span", "stacked-section-page", "Orphanage")
      );
      const path = [
        "arrangements",
        arrangementIndex,
        "unassigned_sections",
        sectionIndex,
      ];
      const jump = el("button", "mini-button", "Focus");
      jump.type = "button";
      jump.addEventListener("click", () => selectSongNode(
        section.title || titleize(section.type),
        path
      ));
      context.append(jump);
      const sectionEditor = renderValue(section, path);
      sectionEditor.classList.add("stacked-section-editor");
      wrapper.append(context, sectionEditor);
      stack.append(wrapper);
    });
  });
  if (!sectionCount) stack.append(el("p", "preview-empty", "This song has no sections."));
  return stack;
}

function renderArrangementEditor(arrangement, path) {
  arrangement.instruments ||= [];
  arrangement.effects ||= [];
  arrangement.midi ||= {};
  arrangement.midi.instrument_patches ||= [];
  const editor = el("div", "arrangement-editor");

  const metadata = el("section", "arrangement-metadata");
  metadata.append(el("p", "eyebrow", "ARRANGEMENT"));
  const metadataGrid = el("div", "arrangement-metadata-grid");
  ["id", "role"].forEach((key) => {
    const field = el("label", "midi-control-field", titleize(key));
    const input = el("input");
    input.value = arrangement[key] || "";
    input.addEventListener("change", () => {
      const next = input.value.trim();
      if (!next) {
        input.value = arrangement[key];
        return;
      }
      if (key === "id" && state.loaded.document.content.arrangements.some(
        (candidate) => candidate !== arrangement && candidate.id === next
      )) {
        input.value = arrangement.id;
        setStatus(`Arrangement ID ${next} already exists.`, "error");
        return;
      }
      mutateDocument(() => {
        arrangement[key] = next;
        state.songSelection.label = key === "role" ? next : state.songSelection.label;
        renderEditor();
      });
    });
    field.append(input);
    metadataGrid.append(field);
  });
  metadata.append(metadataGrid);
  editor.append(metadata);

  if (arrangement.midi.device || arrangement.midi.auto_patch) {
    const warning = el("div", "legacy-routing-warning");
    warning.append(
      el("strong", "", "Legacy primary route is active"),
      el(
        "span",
        "",
        `${arrangement.midi.device || "No device"} / ${arrangement.midi.auto_patch || "No patch"}`
      )
    );
    const clear = el("button", "mini-button danger", "Clear legacy route");
    clear.type = "button";
    clear.addEventListener("click", () => mutateDocument(() => {
      delete arrangement.midi.device;
      delete arrangement.midi.auto_patch;
      renderEditor();
    }));
    warning.append(clear);
    editor.append(warning);
  }

  const instrumentsPanel = el("section", "arrangement-instruments-panel");
  const heading = el("div", "set-panel-heading");
  heading.append(
    el("h2", "", "Instruments"),
    el("span", "helper-text", "These IDs drive section color assignments")
  );
  const addActions = el("div", "arrangement-add-actions");
  const addMidi = el("button", "button primary", "+ MIDI instrument");
  addMidi.type = "button";
  addMidi.addEventListener("click", () => addArrangementInstrument(arrangement, true));
  const addManual = el("button", "button subtle", "+ Manual instrument");
  addManual.type = "button";
  addManual.addEventListener("click", () => addArrangementInstrument(arrangement, false));
  addActions.append(addMidi, addManual);
  heading.append(addActions);
  instrumentsPanel.append(heading);
  const instrumentsGrid = el("div", "arrangement-instruments-grid");
  arrangement.instruments.forEach((instrument, index) =>
    instrumentsGrid.append(renderArrangementInstrument(arrangement, instrument, index))
  );
  if (!arrangement.instruments.length) {
    instrumentsGrid.append(el("p", "preview-empty", "Add MIDI or manual instruments for this arrangement."));
  }
  instrumentsPanel.append(instrumentsGrid);
  editor.append(instrumentsPanel);

  const effects = el("section", "arrangement-effects-panel");
  const effectsHeading = el("div", "set-panel-heading");
  effectsHeading.append(el("h2", "", "Effect changes"));
  const addEffect = el("button", "button subtle", "+ Effect");
  addEffect.type = "button";
  addEffect.addEventListener("click", () => mutateDocument(() => {
    arrangement.effects.push({ device: "rp360x", auto_effect: 1 });
    renderEditor();
  }));
  effectsHeading.append(addEffect);
  effects.append(effectsHeading);
  arrangement.effects.forEach((effect, index) => effects.append(renderArrangementEffect(arrangement, effect, index)));
  if (!arrangement.effects.length) effects.append(el("p", "helper-text", "No arrangement-load effects."));
  editor.append(effects);

  return editor;
}

function addArrangementInstrument(arrangement, midi) {
  const id = nextArrangementInstrumentId(arrangement.instruments);
  mutateDocument(() => {
    const instrument = {
      id,
      name: midi ? "MIDI Instrument" : "Manual Instrument",
      color: midi ? "#00BFFF" : "#FF8C00",
    };
    if (midi && state.midiDeviceFile?.devices?.length) {
      instrument.midi_device = state.midiDeviceFile.devices[0].id;
    }
    arrangement.instruments.push(instrument);
    renderEditor();
  });
}

function nextArrangementInstrumentId(instruments) {
  let number = instruments.length + 1;
  while (instruments.some((instrument) => instrument.id === `instrument-${number}`)) number += 1;
  return `instrument-${number}`;
}

function renderArrangementInstrument(arrangement, instrument, index) {
  const card = el("article", `arrangement-instrument-card${instrument.midi_device ? " midi" : " manual"}`);
  const mapping = arrangement.midi.instrument_patches.find(
    (candidate) => candidate.instrument_id === instrument.id
  );
  const header = el("div", "arrangement-instrument-header");
  const identity = el("div", "arrangement-instrument-identity");
  const name = el("input", "midi-device-name");
  name.value = instrument.name || "";
  name.placeholder = "Instrument name";
  name.addEventListener("input", () => {
    instrument.name = name.value;
    markDirty();
  });
  const id = el("input", "midi-device-id");
  id.value = instrument.id;
  id.placeholder = "instrument-id";
  id.addEventListener("change", () => {
    const oldId = instrument.id;
    const nextId = id.value.trim();
    if (!nextId || arrangement.instruments.some(
      (candidate) => candidate !== instrument && candidate.id === nextId
    )) {
      id.value = oldId;
      setStatus(nextId ? `Instrument ID ${nextId} already exists.` : "Instrument ID is required.", "error");
      return;
    }
    if (nextId === oldId) return;
    mutateDocument(() => {
      instrument.id = nextId;
      arrangement.midi.instrument_patches
        .filter((candidate) => candidate.instrument_id === oldId)
        .forEach((candidate) => { candidate.instrument_id = nextId; });
      arrangement.pages.forEach((page) => page.sections.forEach((section) => {
        section.instruments = (section.instruments || []).map((item) => item === oldId ? nextId : item);
      }));
      arrangement.unassigned_sections?.forEach((section) => {
        section.instruments = (section.instruments || []).map((item) => item === oldId ? nextId : item);
      });
      renderEditor();
    });
  });
  identity.append(name, id);
  const remove = el("button", "button ghost danger", "Delete");
  remove.type = "button";
  remove.addEventListener("click", () => {
    if (!window.confirm(`Delete instrument "${instrument.name || instrument.id}" and remove its section assignments?`)) return;
    mutateDocument(() => {
      arrangement.instruments.splice(index, 1);
      arrangement.midi.instrument_patches = arrangement.midi.instrument_patches.filter(
        (candidate) => candidate.instrument_id !== instrument.id
      );
      arrangement.pages.forEach((page) => page.sections.forEach((section) => {
        section.instruments = (section.instruments || []).filter((item) => item !== instrument.id);
      }));
      arrangement.unassigned_sections?.forEach((section) => {
        section.instruments = (section.instruments || []).filter((item) => item !== instrument.id);
      });
      renderEditor();
    });
  });
  header.append(identity, remove);
  card.append(header);

  const fields = el("div", "arrangement-instrument-fields");
  const colorField = el("label", "midi-control-field", "Display color");
  const color = el("input");
  color.type = "color";
  color.value = /^#[0-9a-f]{6}$/i.test(instrument.color || "") ? instrument.color : "#8fa1a9";
  color.addEventListener("input", () => {
    instrument.color = color.value;
    markDirty();
  });
  colorField.append(color);
  fields.append(colorField);

  const typeField = el("label", "midi-control-field", "Instrument type");
  const type = el("select");
  type.append(
    Object.assign(el("option", "", "Manual / non-MIDI"), { value: "manual" }),
    Object.assign(el("option", "", "MIDI instrument"), { value: "midi" })
  );
  type.value = instrument.midi_device ? "midi" : "manual";
  type.addEventListener("change", () => mutateDocument(() => {
    if (type.value === "manual") {
      delete instrument.midi_device;
      arrangement.midi.instrument_patches = arrangement.midi.instrument_patches.filter(
        (candidate) => candidate.instrument_id !== instrument.id
      );
    } else if (state.midiDeviceFile?.devices?.length) {
      instrument.midi_device = state.midiDeviceFile.devices[0].id;
    }
    renderEditor();
  }));
  typeField.append(type);
  fields.append(typeField);

  if (instrument.midi_device) {
    const devices = state.midiDeviceFile?.devices || [];
    const deviceField = el("label", "midi-control-field", "MIDI device");
    const deviceSelect = el("select");
    const currentDevice = devices.find((device) => device.id === instrument.midi_device);
    if (!currentDevice) {
      deviceSelect.append(Object.assign(el("option", "", instrument.midi_device), {
        value: instrument.midi_device,
      }));
    }
    devices.forEach((device) => {
      const option = el("option", "", `${device.name} · channel ${device.channel}`);
      option.value = device.id;
      deviceSelect.append(option);
    });
    deviceSelect.value = instrument.midi_device;
    deviceSelect.addEventListener("change", () => mutateDocument(() => {
      instrument.midi_device = deviceSelect.value;
      arrangement.midi.instrument_patches = arrangement.midi.instrument_patches.filter(
        (candidate) => candidate.instrument_id !== instrument.id
      );
      renderEditor();
    }));
    deviceField.append(deviceSelect);
    fields.append(deviceField);

    fields.append(renderBankPatchPicker(arrangement, instrument, currentDevice, mapping));
  }
  card.append(fields);
  return card;
}

function patchGroupsForDevice(device) {
  const groups = [];
  if (!device) return groups;
  const inline = Object.entries(device.patches || {});
  if (inline.length) {
    groups.push({
      id: "inline",
      label: "Inline patches",
      patches: inline.sort(([a], [b]) => a.localeCompare(b)).map(([id, patch]) => ({
        id,
        name: patch.name || id,
      })),
    });
  }
  const bank = (state.midiBankChoices || []).find(
    (choice) => choice.path === device?.patch_bank_file
  )?.bank;
  Object.entries(bank?.patch_groups || {}).forEach(([groupId, patchGroup]) => {
    groups.push({
      id: `bank:${groupId}`,
      label: patchGroup.group_name || groupId,
      patches: patchGroup.patches.map((patch) => ({ id: patch.id, name: patch.name })),
    });
  });
  return groups;
}

function renderBankPatchPicker(arrangement, instrument, device, mapping) {
  const picker = el("div", "bank-patch-picker");
  const groups = patchGroupsForDevice(device);
  if (!device || !groups.length) {
    const disabled = el("select");
    disabled.disabled = true;
    disabled.append(el("option", "", "No patches available"));
    picker.append(disabled);
    return picker;
  }
  const key = `${instrument.id}:${device.id}`;
  const selectedPatch = mapping?.auto_patch || "";
  const selectedGroup = groups.find((group) =>
    group.patches.some((patch) => patch.id === selectedPatch)
  )?.id || state.patchGroupSelections[key] || groups[0].id;

  const patchSelect = el("select");
  patchSelect.setAttribute("aria-label", "Auto-load patch");
  const renderPatches = (groupId) => {
    patchSelect.replaceChildren();
    patchSelect.append(Object.assign(el("option", "", "No automatic patch"), { value: "" }));
    const group = groups.find((candidate) => candidate.id === groupId);
    group?.patches.forEach((patch) => {
      const option = el("option", "", `${patch.name} (${patch.id})`);
      option.value = patch.id;
      patchSelect.append(option);
    });
    patchSelect.value = group?.patches.some((patch) => patch.id === selectedPatch)
      ? selectedPatch
      : "";
  };
  if (groups.length > 1) {
    const groupField = el("label", "midi-control-field", "Patch bank / group");
    const groupSelect = el("select");
    groupSelect.setAttribute("aria-label", "Patch bank or group");
    groups.forEach((group) => {
      const option = el("option", "", group.label);
      option.value = group.id;
      groupSelect.append(option);
    });
    groupSelect.value = selectedGroup;
    groupSelect.addEventListener("change", () => {
      state.patchGroupSelections[key] = groupSelect.value;
      renderPatches(groupSelect.value);
    });
    groupField.append(groupSelect);
    picker.append(groupField);
  }
  const patchField = el("label", "midi-control-field", groups.length > 1 ? "Patch" : "Auto-load patch");
  renderPatches(selectedGroup);
  patchSelect.addEventListener("change", () => mutateDocument(() => {
    const selected = patchSelect.value;
    arrangement.midi.instrument_patches = arrangement.midi.instrument_patches.filter(
      (candidate) => candidate.instrument_id !== instrument.id
    );
    if (selected) {
      arrangement.midi.instrument_patches.push({
        instrument_id: instrument.id,
        device: instrument.midi_device,
        auto_patch: selected,
      });
    }
    renderEditor();
  }));
  patchField.append(patchSelect);
  picker.append(patchField);
  return picker;
}

function renderArrangementEffect(arrangement, effect, index) {
  const card = el("div", "arrangement-effect-card");
  const deviceField = el("label", "midi-control-field", "Effect device");
  const device = el("input");
  device.value = effect.device || "";
  device.placeholder = "rp360x";
  device.addEventListener("input", () => {
    effect.device = device.value;
    markDirty();
  });
  deviceField.append(device);
  const presetField = el("label", "midi-control-field", "Preset");
  const preset = el("input");
  preset.type = "number";
  preset.min = "1";
  preset.max = "255";
  preset.value = String(effect.auto_effect ?? 1);
  preset.addEventListener("input", () => {
    const value = Number(preset.value);
    if (Number.isInteger(value) && value > 0) {
      effect.auto_effect = value;
      markDirty();
    }
  });
  presetField.append(preset);
  const remove = el("button", "button ghost danger", "Delete");
  remove.type = "button";
  remove.addEventListener("click", () => mutateDocument(() => {
    arrangement.effects.splice(index, 1);
    renderEditor();
  }));
  card.append(deviceField, presetField, remove);
  return card;
}

function renderCompactListSummary(label, values) {
  const summary = el("div", "compact-summary");
  summary.append(el("span", "compact-summary-label", label));
  summary.append(el("span", "", values.length ? values.join("  ·  ") : "None"));
  return summary;
}

function renderValue(value, path) {
  if (Array.isArray(value)) return renderArray(value, path);
  if (value !== null && typeof value === "object") return renderObject(value, path);
  return renderPrimitive(value, path);
}

function sectionArrangement(path) {
  const arrangementMarker = path.indexOf("arrangements");
  if (arrangementMarker < 0) return null;
  const arrangementIndex = path[arrangementMarker + 1];
  return state.loaded?.document?.content?.arrangements?.[arrangementIndex] || null;
}

function instrumentSwatch(color) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 12 12");
  svg.setAttribute("aria-hidden", "true");
  svg.classList.add("instrument-swatch");
  const circle = document.createElementNS("http://www.w3.org/2000/svg", "circle");
  circle.setAttribute("cx", "6");
  circle.setAttribute("cy", "6");
  circle.setAttribute("r", "5");
  circle.setAttribute("fill", /^#[0-9a-f]{6}$/i.test(color || "") ? color : "#8fa1a9");
  circle.setAttribute("stroke", "#d7e0e3");
  svg.append(circle);
  return svg;
}

function renderInstrumentToggles(section, path) {
  const container = el("div", "instrument-toggles");
  container.setAttribute("aria-label", "Active instruments");
  const arrangement = sectionArrangement(path);
  const instruments = arrangement?.instruments || [];
  if (!instruments.length) {
    container.append(el("span", "instrument-empty", "No instruments"));
    return container;
  }
  section.instruments ||= [];
  instruments.forEach((instrument) => {
    const active = section.instruments.includes(instrument.id);
    const button = el("button", `instrument-toggle${active ? " active" : ""}`);
    button.type = "button";
    button.title = `${active ? "Remove" : "Assign"} ${instrument.name || instrument.id}`;
    button.setAttribute("aria-pressed", String(active));
    button.append(
      instrumentSwatch(instrument.color),
      document.createTextNode(instrument.name || instrument.id)
    );
    button.addEventListener("click", () => mutateDocument(() => {
      const position = section.instruments.indexOf(instrument.id);
      if (position >= 0) section.instruments.splice(position, 1);
      else section.instruments.push(instrument.id);
      renderEditor();
    }));
    container.append(button);
  });
  return container;
}

function renderObject(value, path) {
  if (value?.type === "lyric_cues" && Array.isArray(value.lines)) {
    return renderLyricCueSection(value, path);
  }
  if (value?.type && path.at(-2) === "sections") {
    return renderPlainSection(value, path);
  }
  return renderObjectFields(value, path, new Set());
}

function renderObjectFields(value, path, excluded, fallbackTitle = "") {
  const card = el("section", "object-card");
  const entries = Object.entries(value).filter(([key]) => !excluded.has(key));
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
    card.append(el("span", "primitive-null", fallbackTitle ? `${fallbackTitle} has no editable fields` : "Empty object"));
    return card;
  }
  entries.forEach(([key, child]) => {
    const row = el("div", "field-row");
    const complexChild = Array.isArray(child) || (child !== null && typeof child === "object");
    if (complexChild) row.classList.add("container-row");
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
    const wrapper = el(
      "div",
      `array-item${item?.type === "lyric_cues" ? " lyric-cue-item" : ""}`
    );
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

function renderLyricCueSection(section, path) {
  const card = el("section", "object-card lyric-section");
  const header = el("div", "lyric-section-header");
  const title = el("input", "lyric-section-title");
  title.value = section.title || "";
  title.placeholder = "Section title";
  title.setAttribute("aria-label", "Lyric section title");
  title.addEventListener("focus", () => {
    state.lyricTextSnapshot = snapshotDocument();
  });
  title.addEventListener("input", () => {
    section.title = title.value;
    markDirty();
  });
  title.addEventListener("change", () => {
    commitFocusedLyricText();
  });
  const titleGroup = el("div", "section-title-group");
  titleGroup.append(title, renderInstrumentToggles(section, path));
  const toolbar = el("div", "lyric-toolbar");
  const addEvent = el("button", "mini-button primary", "+ Event");
  addEvent.type = "button";
  addEvent.title = "Insert an event at the selected lyric cursor";
  addEvent.addEventListener("pointerdown", captureActiveLyricSelection);
  addEvent.addEventListener("click", () => insertLyricEvent(section, path));
  const addLyrics = el("button", "mini-button", "+ Lyrics");
  addLyrics.type = "button";
  addLyrics.title = "Split the current lyric box at the cursor";
  addLyrics.addEventListener("pointerdown", captureActiveLyricSelection);
  addLyrics.addEventListener("click", () => insertLyricBox(section, path));
  const addLine = el("button", "mini-button", "+ Lyric line");
  addLine.type = "button";
  addLine.addEventListener("click", () => mutateDocument(() => {
    section.lines.push({ segments: [{ events: [], lyrics: "" }] });
    renderEditor();
  }));
  toolbar.append(addEvent, addLyrics, addLine, sectionDeleteButton(section, path));
  header.append(titleGroup, toolbar);
  card.append(header);
  section.lines.forEach((line, lineIndex) => {
    card.append(renderLyricLine(line, [...path, "lines", lineIndex], section, lineIndex));
  });
  if (!section.lines.length) card.append(el("p", "preview-empty", "Add a lyric line to begin."));
  return card;
}

function renderPlainSection(section, path) {
  const card = el("section", "object-card plain-section");
  const header = el("div", "lyric-section-header");
  const titleGroup = el("div", "section-title-group");
  const title = el("input", "lyric-section-title");
  title.value = section.title || "";
  title.placeholder = "Section title";
  title.setAttribute("aria-label", "Section title");
  title.addEventListener("focus", () => {
    state.lyricTextSnapshot = snapshotDocument();
  });
  title.addEventListener("input", () => {
    section.title = title.value;
    markDirty();
  });
  title.addEventListener("change", commitFocusedLyricText);
  titleGroup.append(title, renderInstrumentToggles(section, path));
  const toolbar = el("div", "lyric-toolbar");
  toolbar.append(sectionDeleteButton(section, path));
  header.append(titleGroup, toolbar);
  card.append(header);

  const content = section.content ||= [];
  content.forEach((line, index) => {
    const row = el("div", "plain-section-line");
    const input = el("input", "field-input");
    input.value = String(line);
    input.setAttribute("aria-label", `Section line ${index + 1}`);
    input.addEventListener("input", () => {
      section.content[index] = input.value;
      markDirty();
    });
    const remove = el("button", "mini-button danger", "×");
    remove.type = "button";
    remove.addEventListener("click", () => mutateDocument(() => {
      section.content.splice(index, 1);
      renderEditor();
    }));
    row.append(input, remove);
    card.append(row);
  });
  const add = el("button", "mini-button", "+ Line");
  add.type = "button";
  add.addEventListener("click", () => mutateDocument(() => {
    section.content.push("");
    renderEditor();
  }));
  card.append(add);
  return card;
}

function sectionDeleteButton(section, path) {
  const button = el("button", "mini-button danger", "Delete section");
  button.type = "button";
  button.title = "Delete this section";
  button.setAttribute("aria-label", `Delete section ${section.title || ""}`.trim());
  button.addEventListener("click", () => deleteSection(section, path));
  return button;
}

function deleteSection(section, path) {
  const label = section.title || titleize(section.type || "section");
  if (!window.confirm(`Delete section "${label}"? You can use Undo until you save.`)) return;
  const sectionsPath = path.slice(0, -1);
  const index = path.at(-1);
  const wasAllSections = state.songSelection?.path?.[0] === "__all_sections__";
  mutateDocument(() => {
    const sections = getAtPath(sectionsPath);
    sections.splice(index, 1);
    if (!wasAllSections) {
      if (sections.length) {
        const nextIndex = Math.min(index, sections.length - 1);
        const next = sections[nextIndex];
        state.songSelection = {
          label: next.title || titleize(next.type || "section"),
          path: [...sectionsPath, nextIndex],
        };
      } else {
        const pagePath = sectionsPath.slice(0, -1);
        const page = getAtPath(pagePath);
        state.songSelection = {
          label: page.id || "Page",
          path: pagePath,
        };
      }
    }
    renderEditor();
  });
}

function renderLyricLine(line, linePath, section, lineIndex) {
  const row = el("div", "lyric-line");
  row.draggable = false;
  const number = el("span", "lyric-line-number", String(lineIndex + 1));
  const canvas = el("div", "lyric-canvas");
  line.segments.forEach((segment, segmentIndex) => {
    segment.events.forEach((event, eventIndex) => {
      const chip = el("button", "event-chip", `[${eventText(event)}]`);
      chip.type = "button";
      chip.draggable = true;
      chip.title = "Click to edit; drag to another lyric segment";
      chip.dataset.lineIndex = String(lineIndex);
      chip.dataset.segmentIndex = String(segmentIndex);
      chip.dataset.eventIndex = String(eventIndex);
      chip.addEventListener("click", () => editLyricEvent(section, pathFor(segment, linePath, segmentIndex), eventIndex));
      chip.addEventListener("keydown", (keyEvent) => {
        if (keyEvent.key === "ArrowLeft" || keyEvent.key === "ArrowRight") {
          keyEvent.preventDefault();
          moveLyricEvent(
            section,
            lineIndex,
            segmentIndex,
            eventIndex,
            keyEvent.key === "ArrowLeft" ? -1 : 1
          );
        }
      });
      chip.addEventListener("dragstart", (dragEvent) => {
        dragEvent.dataTransfer.effectAllowed = "move";
        dragEvent.dataTransfer.setData("text/plain", JSON.stringify({
          sectionPath: linePath.slice(0, -2),
          lineIndex,
          segmentIndex,
          eventIndex,
        }));
        chip.classList.add("dragging");
      });
      chip.addEventListener("dragend", () => chip.classList.remove("dragging"));
      canvas.append(chip);
    });
    const text = el("input", "lyric-text-input");
    text.type = "text";
    text.value = String(segment.lyrics ?? "");
    text.size = Math.max(2, text.value.length || 2);
    text.dataset.linePath = JSON.stringify(linePath);
    text.dataset.segmentIndex = String(segmentIndex);
    text.setAttribute("aria-label", `Lyric line ${lineIndex + 1}, segment ${segmentIndex + 1}`);
    text.addEventListener("focus", () => {
      state.lyricTextSnapshot = snapshotDocument();
      rememberLyricSelection(linePath, segmentIndex, text.selectionStart ?? 0);
    });
    text.addEventListener("click", () => rememberLyricSelection(linePath, segmentIndex, text.selectionStart ?? 0));
    text.addEventListener("keyup", () => rememberLyricSelection(linePath, segmentIndex, text.selectionStart ?? 0));
    text.addEventListener("input", () => {
      segment.lyrics = text.value;
      text.size = Math.max(2, text.value.length || 2);
      rememberLyricSelection(linePath, segmentIndex, text.selectionStart ?? 0);
      markDirty();
    });
    text.addEventListener("change", commitFocusedLyricText);
    text.addEventListener("paste", (pasteEvent) => {
      const pasted = pasteEvent.clipboardData?.getData("text/plain") || "";
      if (!/[\r\n]/.test(pasted)) return;
      pasteEvent.preventDefault();
      pasteLyricText(
        section,
        lineIndex,
        segmentIndex,
        text.selectionStart ?? text.value.length,
        pasted
      );
    });
    text.addEventListener("keydown", (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        splitLyricLineAtCaret(section, lineIndex, segmentIndex, text.selectionStart ?? text.value.length);
      }
      if (event.key === "Backspace" && text.selectionStart === 0 && segmentIndex > 0) {
        event.preventDefault();
        mergeLyricLineSegments(section, lineIndex, segmentIndex - 1, true);
      }
    });
    text.addEventListener("dragover", (event) => event.preventDefault());
    text.addEventListener("drop", (event) => {
      event.preventDefault();
      moveDraggedEvent(section, lineIndex, segmentIndex, event, text);
    });
    canvas.append(text);
  });
  const actions = el("div", "lyric-line-actions");
  const remove = el("button", "mini-button danger", "×");
  remove.type = "button";
  remove.title = "Remove lyric line";
  remove.addEventListener("click", () => mutateDocument(() => {
    section.lines.splice(lineIndex, 1);
    renderEditor();
  }));
  actions.append(remove);
  row.append(number, canvas, actions);
  return row;
}

function pathFor(segment, linePath, segmentIndex) {
  void segment;
  return [...linePath, "segments", segmentIndex];
}

function rememberLyricSelection(linePath, segmentIndex, offset) {
  state.lyricSelection = { linePath, segmentIndex, offset };
}

function captureActiveLyricSelection() {
  const active = document.activeElement;
  if (!active?.classList?.contains("lyric-text-input")) return;
  rememberLyricSelection(
    JSON.parse(active.dataset.linePath),
    Number(active.dataset.segmentIndex),
    active.selectionStart ?? 0
  );
}

function commitFocusedLyricText() {
  if (state.lyricTextSnapshot && JSON.stringify(state.lyricTextSnapshot) !== JSON.stringify(state.loaded.document)) {
    state.history.push(state.lyricTextSnapshot);
    if (state.history.length > 100) state.history.shift();
    state.future = [];
  }
  state.lyricTextSnapshot = null;
  updateHistoryButtons();
}

function splitLyricLineAtCaret(section, lineIndex, segmentIndex, offset) {
  commitFocusedLyricText();
  mutateDocument(() => {
    const line = section.lines[lineIndex];
    const segment = line.segments[segmentIndex];
    const before = segment.lyrics.slice(0, offset);
    const after = segment.lyrics.slice(offset);
    segment.lyrics = before;
    line.segments.splice(segmentIndex + 1, 0, { events: [], lyrics: after });
    const next = { segments: line.segments.splice(segmentIndex + 1) };
    if (!next.segments.length) next.segments.push({ events: [], lyrics: "" });
    section.lines.splice(lineIndex + 1, 0, next);
    renderEditor();
  });
}

function pasteLyricText(section, lineIndex, segmentIndex, offset, pasted) {
  const pastedLines = pasted.replace(/\r\n?/g, "\n").split("\n");
  commitFocusedLyricText();
  mutateDocument(() => {
    const source = section.lines[lineIndex];
    const segment = source.segments[segmentIndex];
    const before = segment.lyrics.slice(0, offset);
    const after = segment.lyrics.slice(offset);
    segment.lyrics = `${before}${pastedLines[0]}`;
    const continuation = source.segments.splice(segmentIndex + 1);
    const added = pastedLines.slice(1).map((lyrics) => ({
      segments: [{ events: [], lyrics }],
    }));
    added.at(-1).segments.push(
      { events: [], lyrics: after },
      ...structuredClone(continuation)
    );
    added.at(-1).segments = LyricModel.normalizeSegments(added.at(-1).segments);
    section.lines.splice(lineIndex + 1, 0, ...added);
    if (!added.length) segment.lyrics += after;
    renderEditor();
  });
}

function mergeLyricLineSegments(section, lineIndex, previousIndex) {
  commitFocusedLyricText();
  mutateDocument(() => {
    const line = section.lines[lineIndex];
    const previous = line.segments[previousIndex];
    const current = line.segments[previousIndex + 1];
    if (current.events.length) return;
    previous.lyrics += current.lyrics;
    line.segments.splice(previousIndex + 1, 1);
    renderEditor();
  });
}

async function insertLyricEvent(section, sectionPath) {
  if (!lyricSelectionBelongsTo(sectionPath)) {
    setStatus("Place the cursor in a lyric line before inserting an event.", "error");
    return;
  }
  const event = await requestEvent();
  if (!event) return;
  commitFocusedLyricText();
  mutateDocument(() => {
    const lineIndex = state.lyricSelection.linePath.at(-1);
    const segmentIndex = state.lyricSelection.segmentIndex;
    const offset = state.lyricSelection.offset;
    const line = section.lines[lineIndex];
    const segment = line.segments[segmentIndex];
    const before = { events: structuredClone(segment.events), lyrics: segment.lyrics.slice(0, offset) };
    const beforeEvents = offset === 0 ? [] : before.events;
    before.events = beforeEvents;
    const after = {
      events: offset === 0 ? [...segment.events, event] : [event],
      lyrics: segment.lyrics.slice(offset),
    };
    line.segments.splice(segmentIndex, 1, ...(before.lyrics ? [before] : []), after);
    section.lines[lineIndex].segments = LyricModel.normalizeSegments(line.segments);
    renderEditor();
  });
}

function lyricSelectionBelongsTo(sectionPath) {
  return state.lyricSelection
    && state.lyricSelection.linePath.slice(0, -2).every((part, index) =>
      part === sectionPath[index]
    );
}

function insertLyricBox(section, sectionPath) {
  if (!lyricSelectionBelongsTo(sectionPath)) {
    setStatus("Place the cursor in a lyric line before adding another lyric box.", "error");
    return;
  }
  commitFocusedLyricText();
  mutateDocument(() => {
    const { linePath, segmentIndex, offset } = state.lyricSelection;
    const lineIndex = linePath.at(-1);
    const segment = section.lines[lineIndex].segments[segmentIndex];
    const before = segment.lyrics.slice(0, offset);
    const after = segment.lyrics.slice(offset);
    segment.lyrics = before;
    section.lines[lineIndex].segments.splice(
      segmentIndex + 1,
      0,
      { events: [], lyrics: after || "" }
    );
    renderEditor();
  });
}

async function editLyricEvent(section, segmentPath, eventIndex) {
  const segment = getAtPath(segmentPath);
  const event = await requestEvent(segment.events[eventIndex], true);
  if (event === null) return;
  if (event === false) {
    mutateDocument(() => {
      segment.events.splice(eventIndex, 1);
      section.lines.forEach((line) => {
        line.segments = LyricModel.normalizeSegments(line.segments);
      });
      renderEditor();
    });
    return;
  }
  mutateDocument(() => {
    segment.events[eventIndex] = event;
    renderEditor();
  });
}

function moveDraggedEvent(section, targetLineIndex, targetSegmentIndex, dragEvent) {
  let payload;
  try {
    payload = JSON.parse(dragEvent.dataTransfer.getData("text/plain"));
  } catch {
    return;
  }
  mutateDocument(() => {
    const sourceLine = section.lines[payload.lineIndex];
    const [event] = sourceLine.segments[payload.segmentIndex].events.splice(payload.eventIndex, 1);
    if (!event) return;
    section.lines[targetLineIndex].segments[targetSegmentIndex].events.push(event);
    section.lines.forEach((line) => {
      line.segments = LyricModel.normalizeSegments(line.segments);
    });
    renderEditor();
  });
}

function moveLyricEvent(section, lineIndex, segmentIndex, eventIndex, direction) {
  const target = segmentIndex + direction;
  const segments = section.lines[lineIndex].segments;
  if (target < 0 || target >= segments.length) {
    setStatus("Event is already at the edge of this lyric line.");
    return;
  }
  mutateDocument(() => {
    const [event] = segments[segmentIndex].events.splice(eventIndex, 1);
    segments[target].events.push(event);
    section.lines[lineIndex].segments = LyricModel.normalizeSegments(segments);
    renderEditor();
  });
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
    resetHistory();
    renderCatalog();
    renderHeader();
    renderRaw();
    if (saved?.runtime?.reloaded) {
      setStatus(`Saved ${state.selectedPath} and reloaded the TUI`, "success");
    } else if (saved?.runtime?.available) {
      setStatus(`Saved, but TUI reload failed: ${saved.runtime.message}`, "error");
    } else {
      setStatus(`Saved ${state.selectedPath}; restart the TUI to apply changes.`, "success");
    }
  });
}

async function openBackups() {
  if (!state.loaded) return;
  const list = $("backup-list");
  const error = $("backup-error");
  list.replaceChildren();
  error.hidden = true;
  $("backup-dialog").showModal();
  try {
    const backups = await apiJson(`/api/backups/${encodeURIComponent(state.selectedPath)}`);
    if (!backups.length) {
      list.append(el("p", "helper-text", "No backups are available for this document."));
      return;
    }
    backups.forEach((backup) => {
      const row = el("div", "backup-row");
      const details = el("div", "backup-details");
      details.append(
        el("strong", "", new Date(backup.modified).toLocaleString()),
        el("span", "document-meta", `${backup.bytes} bytes · ${backup.path}`)
      );
      const restore = el("button", "button subtle", "Restore");
      restore.type = "button";
      restore.addEventListener("click", () => restoreBackup(backup.path));
      row.append(details, restore);
      list.append(row);
    });
  } catch (backupError) {
    error.textContent = backupError.message;
    error.hidden = false;
  }
}

async function restoreBackup(backupPath) {
  if (!window.confirm("Restore this backup? The current document will itself be backed up first.")) return;
  try {
    const restored = await apiJson("/api/restore", {
      method: "POST",
      body: JSON.stringify({
        path: state.selectedPath,
        backup_path: backupPath,
        expected_revision: state.loaded.revision,
      }),
    });
    state.loaded.revision = restored.revision;
    $("backup-dialog").close();
    await loadDocument(state.selectedPath);
    setStatus(
      restored.runtime?.reloaded
        ? "Backup restored and TUI reloaded"
        : "Backup restored; restart the TUI if live reload is unavailable",
      "success"
    );
  } catch (error) {
    $("backup-error").textContent = error.message;
    $("backup-error").hidden = false;
  }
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
  resetHistory();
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
      unassigned_sections: [],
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
    if (getToken()) {
      const runtime = await apiJson("/api/runtime/status");
      const runtimeIndicator = $("runtime-indicator");
      runtimeIndicator.className = `health-indicator ${runtime.available ? "ok" : "bad"}`;
      runtimeIndicator.textContent = runtime.available ? "TUI live" : "TUI offline";
      runtimeIndicator.title = runtime.message;
    }
  } catch (error) {
    indicator.className = "health-indicator bad";
    indicator.textContent = "API unavailable";
    setStatus(error.message, "error");
  }
}

function openAiAssistant() {
    if (!getToken()) {
      setStatus("Enter the editor bearer token before using the AI assistant.", "error");
      elements.token.focus();
      return;
    }
    setAiStatus("Ready");
    $("ai-error").hidden = true;
    $("ai-dialog").showModal();
}

function setAiStatus(message, level = "") {
    const status = $("ai-job-status");
    status.textContent = message;
    status.className = `ai-job-status ${level}`.trim();
}

function setAiError(message) {
    const error = $("ai-error");
    error.textContent = message;
    error.hidden = !message;
}

async function startAiGeneration(event) {
    event.preventDefault();
    const source = $("ai-source").value.trim();
    const context = $("ai-context").value.trim();
    if (!source || !context) {
      setAiError("Both performance context and source text are required.");
      return;
    }
    setAiError("");
    $("ai-generate").disabled = true;
    $("ai-cancel-job").hidden = false;
    setAiStatus("Queued");
    try {
      const response = await apiJson("/api/ai/jobs", {
        method: "POST",
        body: JSON.stringify({ source, context }),
      });
      state.aiJobId = response.id;
      pollAiJob();
    } catch (error) {
      $("ai-generate").disabled = false;
      $("ai-cancel-job").hidden = true;
      setAiError(error.message);
      setAiStatus("Failed", "error");
    }
}

async function pollAiJob() {
    clearTimeout(state.aiPollTimer);
    if (!state.aiJobId) return;
    try {
      const job = await apiJson(`/api/ai/jobs/${encodeURIComponent(state.aiJobId)}`);
      setAiStatus(titleize(job.status), job.status === "failed" ? "error" : "");
      if (job.status === "review_required") {
        state.aiDraft = job.draft;
        state.aiJobId = null;
        $("ai-generate").disabled = false;
        $("ai-cancel-job").hidden = true;
        $("ai-dialog").close();
        showAiDraft(job.draft);
        return;
      }
      if (job.status === "failed") {
        setAiError(job.error || "AI generation failed.");
        $("ai-generate").disabled = false;
        $("ai-cancel-job").hidden = true;
        state.aiJobId = null;
        return;
      }
      if (job.status === "cancelled") {
        setAiError("Generation was cancelled.");
        $("ai-generate").disabled = false;
        $("ai-cancel-job").hidden = true;
        state.aiJobId = null;
        return;
      }
      state.aiPollTimer = setTimeout(pollAiJob, 900);
    } catch (error) {
      setAiError(error.message);
      setAiStatus("Failed", "error");
      $("ai-generate").disabled = false;
      $("ai-cancel-job").hidden = true;
    }
}

async function cancelAiJob() {
    if (!state.aiJobId) return;
    clearTimeout(state.aiPollTimer);
    await api(`/api/ai/jobs/${encodeURIComponent(state.aiJobId)}`, { method: "DELETE" });
    state.aiJobId = null;
    $("ai-generate").disabled = false;
    $("ai-cancel-job").hidden = true;
    setAiStatus("Cancelled");
}

function showAiDraft(draft) {
    $("ai-review-title").textContent = draft.song?.title || "Generated draft";
    $("ai-review-yaml").value = draft.yaml;
    const slug = String(draft.song?.id || "generated-song")
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/g, "-");
    $("ai-draft-path").value = `songs/${slug || "generated-song"}.yaml`;
    $("ai-review-dialog").showModal();
}

function openAiDraft(event) {
    event.preventDefault();
    const path = $("ai-draft-path").value.trim();
    const draft = state.aiDraft;
    if (!path || !draft?.song) {
      setAiError("A valid new song path is required.");
      return;
    }
    if (state.dirty && !window.confirm("Discard current unsaved changes and open the AI draft?")) return;
    state.loaded = {
      kind: "song",
      path,
      revision: null,
      document: { kind: "song", content: structuredClone(draft.song) },
      yaml: draft.yaml,
    };
    state.selectedPath = path;
    state.activeKind = "song";
    state.dirty = true;
    state.aiDraft = null;
    resetHistory();
    $("ai-review-dialog").close();
    renderNav();
    renderCatalog();
    renderEditor();
    setStatus(`Opened AI draft at ${path}. Review and save explicitly.`, "success");
}

async function loadAiFile(event) {
    const file = event.target.files?.[0];
    if (!file) return;
    if (file.size > 512 * 1024) {
      setAiError("Text artifact must be 512 KB or smaller.");
      return;
    }
    try {
      $("ai-source").value = await file.text();
      $("ai-file-name").textContent = file.name;
      setAiError("");
    } catch (error) {
      setAiError(`Could not read ${file.name}: ${error.message}`);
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
$("ai-button").addEventListener("click", openAiAssistant);
$("backup-button").addEventListener("click", openBackups);
$("backup-dialog-close").addEventListener("click", () => $("backup-dialog").close());
$("ai-dialog-form").addEventListener("submit", startAiGeneration);
$("ai-dialog-close").addEventListener("click", () => {
  if (!state.aiJobId) $("ai-dialog").close();
  else setAiError("Cancel the active job before closing.");
});
$("ai-cancel-job").addEventListener("click", cancelAiJob);
$("ai-file").addEventListener("change", loadAiFile);
$("ai-review-form").addEventListener("submit", openAiDraft);
$("ai-review-cancel").addEventListener("click", () => {
  state.aiDraft = null;
  $("ai-review-dialog").close();
});

$("refresh-button").addEventListener("click", refreshCatalog);
$("new-document").addEventListener("click", () => withBusy("Preparing new document…", newDocument));
elements.search.addEventListener("input", renderCatalog);
$("save-button").addEventListener("click", saveDocument);
$("undo-button").addEventListener("click", undoDocument);
$("redo-button").addEventListener("click", redoDocument);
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
document.addEventListener("keydown", (event) => {
  const tag = document.activeElement?.tagName;
  const inTextField = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
  if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === "z" && !inTextField) {
    event.preventDefault();
    if (event.shiftKey) redoDocument();
    else undoDocument();
  }
});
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
