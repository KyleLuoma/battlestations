"use strict";

(function installLyricModel(global) {
  function eventId() {
    return global.crypto?.randomUUID?.() || `event-${Date.now()}-${Math.random()}`;
  }

  function segmentsToLine(line) {
    let text = "";
    const anchors = [];
    for (const segment of line?.segments || []) {
      if (segment?.events?.length) {
        anchors.push({
          id: eventId(),
          offset: text.length,
          events: structuredClone(segment.events),
        });
      }
      text += String(segment?.lyrics ?? "");
    }
    return { id: eventId(), text, anchors };
  }

  function anchorsAtOffset(anchors, offset) {
    return anchors
      .filter((anchor) => anchor.offset === offset)
      .flatMap((anchor) => anchor.events);
  }

  function lineToSegments(editorLine) {
    const text = String(editorLine?.text ?? "");
    const offsets = [...new Set((editorLine?.anchors || []).map((anchor) =>
      Math.max(0, Math.min(text.length, Number(anchor.offset) || 0))
    ))].sort((a, b) => a - b);
    const segments = [];
    if (!offsets.length) return [{ events: [], lyrics: text }];
    for (let index = 0; index < offsets.length; index += 1) {
      const offset = offsets[index];
      if (index === 0 && offset > 0) {
        segments.push({ events: [], lyrics: text.slice(0, offset) });
      }
      const nextOffset = offsets[index + 1] ?? text.length;
      segments.push({
        events: anchorsAtOffset(editorLine.anchors, offset),
        lyrics: text.slice(offset, nextOffset),
      });
    }
    return normalizeSegments(segments);
  }

  function normalizeSegments(segments) {
    const normalized = [];
    for (const segment of segments) {
      const events = structuredClone(segment.events || []);
      const lyrics = String(segment.lyrics ?? "");
      const previous = normalized.at(-1);
      if (!events.length && previous && !previous.events.length) {
        previous.lyrics += lyrics;
      } else if (previous && !previous.lyrics && events.length) {
        previous.events.push(...events);
      } else if (events.length || lyrics) {
        normalized.push({ events, lyrics });
      }
    }
    if (!normalized.length) normalized.push({ events: [], lyrics: "" });
    return normalized;
  }

  function insertEvents(line, offset, events) {
    const editorLine = segmentsToLine(line);
    const existing = editorLine.anchors.find((anchor) => anchor.offset === offset);
    if (existing) existing.events.push(...structuredClone(events));
    else editorLine.anchors.push({ id: eventId(), offset, events: structuredClone(events) });
    return { segments: lineToSegments(editorLine) };
  }

  global.LyricModel = Object.freeze({
    segmentsToLine,
    lineToSegments,
    normalizeSegments,
    insertEvents,
  });
})(globalThis);
