import type { Health } from "../api-types/Health.ts";
import { Problem, ReadProblem } from "./Problem.tsx";
import type { Loaded } from "./use-api.ts";

/** What is broken now, the most serious first. Screen readers say a new one by themselves. */
export function StatusLine({ health }: { health: Loaded<Health> }) {
  const { data, error } = health;
  return (
    <div aria-live="polite">
      {error && <ReadProblem loaded={health} />}
      {data?.start_problem && (
        <Problem>
          <span>{data.start_problem}</span>
        </Problem>
      )}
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
