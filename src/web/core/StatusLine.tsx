import type { CanvasConnection } from "../api-types/CanvasConnection.ts";
import type { Health } from "../api-types/Health.ts";
import { CanvasProblem } from "../canvas/CanvasProblem.tsx";
import { Problem, ReadProblem } from "./Problem.tsx";
import type { Loaded } from "./use-api.ts";

type Props = { health: Loaded<Health>; canvas?: CanvasConnection | null };

/** What is broken now, the most serious first. Screen readers say a new one by themselves. */
export function StatusLine({ health, canvas }: Props) {
  const { data, error } = health;
  return (
    <div aria-live="polite">
      {error && <ReadProblem loaded={health} />}
      {data?.start_problem && (
        <Problem>
          <span>{data.start_problem}</span>
        </Problem>
      )}
      {canvas?.is_problem && <CanvasProblem connection={canvas} />}
      {data?.job_problems.map((job) => (
        <Problem key={job.name}>
          <span>{job.message}</span>
        </Problem>
      ))}
      {data?.phone_problem && (
        <Problem>
          <span>{data.phone_problem}</span>
        </Problem>
      )}
    </div>
  );
}
