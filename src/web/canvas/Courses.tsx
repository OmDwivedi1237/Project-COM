import { useState } from "react";
import type { CanvasInfo } from "../api-types/CanvasInfo.ts";
import { ReadProblem } from "../core/Problem.tsx";
import { useApi } from "../core/use-api.ts";
import { ChooseCourses } from "./ChooseCourses.tsx";
import { ConnectPage } from "./ConnectPage.tsx";

/** The first page: connects Canvas, and once that is done, shows its courses. */
export function Courses() {
  const canvas = useApi<CanvasInfo>("/api/canvas");
  /** Of the student who has just connected Canvas. */
  const [greeting, setGreeting] = useState<string>();
  if (canvas.data?.connection) return <ChooseCourses greeting={greeting} />;
  if (canvas.data) {
    const greet = (name: string | null) => setGreeting(name ? `Hello, ${name}` : "Canvas is connected");
    return <ConnectPage info={canvas.data} onConnected={greet} />;
  }
  return (
    <>
      {canvas.error && (
        <ReadProblem loaded={canvas} role="alert">
          Your courses can't be shown.
        </ReadProblem>
      )}
      <div className="page">
        <title>Courses - Project COM</title>
        <header className="page-head">
          <h1>Courses</h1>
        </header>
        {canvas.loading && (
          <div className="column" role="status" aria-label="Loading your courses">
            <div className="waiting" />
          </div>
        )}
      </div>
    </>
  );
}
