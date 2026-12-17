import { describe, expect, it } from "vitest";
import { findLectureMaterials, lectureRegex } from "../src/slides/match";
import type { Material } from "../src/lib/types";

const mat = (title: string, kind: Material["kind"] = "file"): Material => ({ id: title, course_id: 1, title, html_url: `https://x/${title}`, download_url: null, kind });

describe("lectureRegex", () => {
  const hits = (n: number, titles: string[]) => titles.filter((t) => lectureRegex(n).test(t));
  it("matches common numbered styles", () => {
    expect(hits(7, ["Lecture 7.pdf", "Lecture07_final.pptx", "lecture_7 enzymes", "L07 - Kinetics.pdf", "Lec 7", "Lect. 7 slides", "CHEM101 Lecture-7"]))
      .toHaveLength(7);
  });
  it("does not confuse 7 with 17/70 or unrelated words", () => {
    expect(hits(7, ["Lecture 17.pdf", "Lecture 70", "Lab 7 handout", "Problem Set 7", "Syllabus 2026", "Lecture 1"])).toEqual([]);
  });
});

describe("findLectureMaterials", () => {
  it("prefers files/PDFs and dedupes module links with the same name", () => {
    const out = findLectureMaterials([mat("Lecture 3", "module_item"), mat("Lecture 3.pdf"), mat("Lecture 4.pdf"), mat("L03 notes", "module_item")], 3);
    expect(out.map((m) => m.title)).toEqual(["Lecture 3.pdf", "L03 notes"]);
  });
});
