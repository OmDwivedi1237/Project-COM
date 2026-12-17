import type { Link, Material } from "../lib/types";

/**
 * Regex for "lecture N" in the common numbered naming styles:
 *   "Lecture 7", "Lecture07", "lecture_7_final.pdf", "L07 - Enzymes", "Lec 7", "Lect. 7", "#7"
 * Never matches 17 / 70 when looking for 7.
 */
export function lectureRegex(n: number): RegExp {
  return new RegExp(`(?:^|[^a-z0-9])(?:lecture|lect|lec|l)[\\s_\\-.#:]*0*${n}(?![0-9])`, "i");
}

export function findLectureMaterials(materials: Material[], n: number): Material[] {
  const re = lectureRegex(n);
  const seen = new Set<string>();
  const hits = materials
    .filter((m) => re.test(m.title))
    // Prefer actual files, then module links; PDFs/slides first.
    .sort((a, b) => score(b) - score(a));
  return hits.filter((m) => {
    const key = m.title.toLowerCase().replace(/\.(pdf|pptx?|key)$/, "");
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

function score(m: Material): number {
  let s = m.kind === "file" ? 2 : 1;
  if (/\.(pdf|pptx?)$/i.test(m.title) || /slide/i.test(m.title)) s += 2;
  return s;
}

export const materialsToLinks = (ms: Material[]): Link[] => ms.map((m) => ({ title: m.title, url: m.html_url }));
