import { describe, expect, it } from "vitest";
import { normalizeDate, normalizeDays, normalizeTime } from "../src/syllabus/normalize";
import { cleanExtraction } from "../src/syllabus/extract";
import { extractJson } from "../src/llm/provider";
import { normalizeBaseUrl, parseNextLink } from "../src/canvas/client";
import { parseChatReply } from "../src/chat/chat";
import { htmlToText } from "../src/lib/text";

describe("syllabus normalizers", () => {
  it("days", () => {
    expect(normalizeDays(["Mon", "Wednesday", "fri"])).toEqual([1, 3, 5]);
    expect(normalizeDays(["MWF"])).toEqual([1, 3, 5]);
    expect(normalizeDays(["TTh"])).toEqual([2, 4]);
    expect(normalizeDays(["TR"])).toEqual([2, 4]);
  });
  it("times", () => {
    expect(normalizeTime("10:00 AM")).toBe("10:00");
    expect(normalizeTime("2pm")).toBe("14:00");
    expect(normalizeTime("12:30 p.m.")).toBe("12:30");
    expect(normalizeTime("14:05")).toBe("14:05");
    expect(normalizeTime("noonish")).toBeNull();
  });
  it("dates", () => {
    expect(normalizeDate("2026-09-14")).toBe("2026-09-14");
    expect(normalizeDate("2026-02-30")).toBeNull();
    expect(normalizeDate("Sept 14")).toBeNull();
  });
  it("cleanExtraction drops junk items and coerces types", () => {
    const r = cleanExtraction({
      meeting: { days: ["Tue", "Thu"], start_time: "9:30 AM", end_time: "10:45 AM" },
      term_start: "2026-08-25", term_end: "2026-12-11", no_class_dates: ["2026-11-26", "bad"],
      items: [{ date: "2026-10-08", type: "EXAM", title: "Midterm" }, { date: null, type: "quiz", title: "x" }, { date: "2026-09-01", type: "weird", title: "Thing" }],
    });
    expect(r.days).toEqual([2, 4]);
    expect(r.start_time).toBe("09:30");
    expect(r.no_class_dates).toEqual(["2026-11-26"]);
    expect(r.items).toEqual([{ date: "2026-09-01", type: "other", title: "Thing" }, { date: "2026-10-08", type: "exam", title: "Midterm" }]);
  });
});

describe("extractJson", () => {
  it("handles fences and chatter", () => {
    expect(extractJson('```json\n{"a":1}\n```')).toEqual({ a: 1 });
    expect(extractJson('Sure! Here you go: {"a":{"b":"}"}} hope that helps')).toEqual({ a: { b: "}" } });
  });
  it("throws when there is no JSON", () => {
    expect(() => extractJson("no json here")).toThrow();
  });
});

describe("canvas helpers", () => {
  it("parses rel=next from Link headers", () => {
    const h = '<https://c.edu/api/v1/courses?page=1>; rel="current",<https://c.edu/api/v1/courses?page=2>; rel="next"';
    expect(parseNextLink(h)).toBe("https://c.edu/api/v1/courses?page=2");
    expect(parseNextLink('<https://c.edu/x>; rel="last"')).toBeNull();
  });
  it("normalizes base URLs", () => {
    expect(normalizeBaseUrl("canvas.school.edu/")).toBe("https://canvas.school.edu");
    expect(normalizeBaseUrl("https://canvas.school.edu/api/v1")).toBe("https://canvas.school.edu");
  });
});

describe("chat + html", () => {
  it("parses actions and falls back to plain text", () => {
    expect(parseChatReply('{"reply":"ok","action":{"type":"mark_missed","course_id":"7","date":"2026-09-09"}}')).toEqual({
      reply: "ok", action: { type: "mark_missed", course_id: 7, date: "2026-09-09" },
    });
    expect(parseChatReply('{"reply":"hi","action":{"type":"hack"}}')).toEqual({ reply: "hi", action: null });
    expect(parseChatReply("just text")).toEqual({ reply: "just text", action: null });
  });
  it("strips html", () => {
    expect(htmlToText("<p>Hello&nbsp;<b>world</b></p><p>Line 2</p>")).toBe("Hello world\nLine 2");
  });
});
