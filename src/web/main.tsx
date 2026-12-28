import { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import type { Health } from "./api-types/Health.ts";
import { callApi } from "./core/call-api.ts";

// The tests of the real window call routes through this. The installer build leaves the line out.
if (import.meta.env.MODE === "window-test") Object.assign(window, { callApi });

function LastJob() {
  const [lastJobAt, setLastJobAt] = useState<string | null>(null);
  const [problem, setProblem] = useState("");

  useEffect(() => {
    readLastJob().then(setLastJobAt, (error: unknown) => setProblem(String(error)));
  }, []);

  if (problem) return <p role="alert">{problem}</p>;
  return <p>Last job: {lastJobAt ? <time dateTime={lastJobAt}>{lastJobAt}</time> : "none yet"}</p>;
}

async function readLastJob(): Promise<string | null> {
  const answer = await callApi("/api/health");
  const body = await answer.json();
  if (!answer.ok) throw new Error(body.error.message);
  return (body as Health).last_job_at;
}

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root");
createRoot(root).render(
  <main>
    <LastJob />
  </main>,
);
