/** Pure helpers that clean up what a (possibly small) model extracts from a syllabus. */

const DAY_MAP: Record<string, number> = {
  su: 0, sun: 0, sunday: 0, u: 0,
  m: 1, mo: 1, mon: 1, monday: 1,
  t: 2, tu: 2, tue: 2, tues: 2, tuesday: 2,
  w: 3, we: 3, wed: 3, wednesday: 3,
  r: 4, th: 4, thu: 4, thur: 4, thurs: 4, thursday: 4,
  f: 5, fr: 5, fri: 5, friday: 5,
  s: 6, sa: 6, sat: 6, saturday: 6,
};

/** ["Mon","Wed","Fri"] or ["MWF"] or ["TTh"] -> [1,3,5] / [2,4] */
export function normalizeDays(input: (string | number)[]): number[] {
  const out = new Set<number>();
  for (const raw of input) {
    if (typeof raw === "number") {
      if (raw >= 0 && raw <= 6) out.add(raw);
      continue;
    }
    const s = raw.trim().toLowerCase().replace(/[.,]/g, "");
    if (s in DAY_MAP) {
      out.add(DAY_MAP[s]);
      continue;
    }
    // Compact forms like "MWF", "TTh", "TR"
    const tokens = s.match(/th|tu|su|sa|[mtwrfsu]/g) ?? [];
    if (tokens.join("") === s) for (const t of tokens) if (t in DAY_MAP) out.add(DAY_MAP[t]);
  }
  return [...out].sort();
}

/** "10:00 AM" / "2pm" / "14:30" -> "HH:MM" (24h). Returns null if unparseable. */
export function normalizeTime(input: string | null | undefined): string | null {
  if (!input) return null;
  const m = input.trim().toLowerCase().match(/^(\d{1,2})(?::(\d{2}))?\s*(a\.?m\.?|p\.?m\.?)?$/);
  if (!m) return null;
  let h = Number(m[1]);
  const min = Number(m[2] ?? 0);
  const ap = m[3]?.[0];
  if (ap === "p" && h < 12) h += 12;
  if (ap === "a" && h === 12) h = 0;
  if (h > 23 || min > 59) return null;
  return `${String(h).padStart(2, "0")}:${String(min).padStart(2, "0")}`;
}

/** Accept only real YYYY-MM-DD dates. */
export function normalizeDate(input: string | null | undefined): string | null {
  if (!input) return null;
  const m = input.trim().match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (!m) return null;
  const d = new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
  if (d.getMonth() !== Number(m[2]) - 1) return null;
  return `${m[1]}-${m[2]}-${m[3]}`;
}
