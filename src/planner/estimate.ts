import { z } from "zod";
import { llmJson, type LlmConfig } from "../llm/provider";
import type { FetchLike } from "../platform/http";
import type { Task } from "../lib/types";

/** Fallback effort guess when no LLM is configured (or it fails). */
export function defaultEstimate(t: Pick<Task, "kind" | "points">): number {
  switch (t.kind) {
    case "catchup":
      return 60;
    case "exam":
      return 180;
    case "quiz":
      return 30;
    case "reading":
      return 45;
  }
  const p = t.points;
  if (p == null) return 60;
  if (p <= 10) return 30;
  if (p <= 50) return 60;
  if (p <= 100) return 120;
  return 180;
}

const EstSchema = z.object({
  estimates: z.array(z.object({ id: z.string(), minutes: z.coerce.number() })),
});

export const clampMinutes = (m: number) => Math.max(15, Math.min(600, Math.round(m / 5) * 5));

/** Ask the model for minutes-of-work guesses in batches of 15. Returns id -> minutes. */
export async function estimateWithLlm(
  cfg: LlmConfig,
  tasks: Task[],
  courseLabel: (id: number | null) => string,
  fetchImpl?: FetchLike,
): Promise<Map<string, number>> {
  const out = new Map<string, number>();
  for (let i = 0; i < tasks.length; i += 15) {
    const batch = tasks.slice(i, i + 15).map((t) => ({
      id: t.id,
      course: courseLabel(t.course_id),
      kind: t.kind,
      title: t.title,
      points: t.points,
      description: (t.description ?? "").slice(0, 300),
    }));
    const res = await llmJson(
      cfg,
      [
        { role: "system", content: "You estimate how long college coursework takes a typical first-year student. Reply with ONLY JSON." },
        {
          role: "user",
          content: `Estimate total focused work minutes for each task (exams = total study/prep time). Return {"estimates":[{"id":"...","minutes":60}]} with one entry per task.\n\n${JSON.stringify(batch)}`,
        },
      ],
      EstSchema,
      fetchImpl,
    );
    for (const e of res.estimates) if (batch.some((b) => b.id === e.id) && e.minutes > 0) out.set(e.id, clampMinutes(e.minutes));
  }
  return out;
}
