import { useState } from "react";
import { useLocation } from "react-router";
import type { CanvasInfo } from "../api-types/CanvasInfo.ts";
import type { FollowedCourse } from "../api-types/FollowedCourse.ts";
import { ReadProblem } from "../core/Problem.tsx";
import { useApi } from "../core/use-api.ts";
import { BACK, ChooseCourses } from "./ChooseCourses.tsx";
import { ConnectPage } from "./ConnectPage.tsx";
import { CoursesPage } from "./CoursesPage.tsx";

/** The first page: connects Canvas, lets the student choose the courses, and from then on shows them. */
export function Courses() {
  const canvas = useApi<CanvasInfo>("/api/canvas");
  const followed = useApi<FollowedCourse[]>("/api/courses/followed");
  /** Of the student who has just connected Canvas. */
  const [greeting, setGreeting] = useState<string>();
  const [hasJustChosen, setHasJustChosen] = useState(false);
  const isBack = useLocation().state === BACK;
  const connection = canvas.data?.connection;
  if (canvas.data && !connection) {
    const greet = (name: string | null) => setGreeting(name ? `Hello, ${name}` : "Canvas is connected");
    return <ConnectPage info={canvas.data} onConnected={greet} />;
  }
  if (connection && followed.data?.length === 0) {
    return <ChooseCourses greeting={greeting} onChosen={() => setHasJustChosen(true)} />;
  }
  const failed = canvas.error ? canvas : followed;
  return (
    <>
      {failed.error && (
        <ReadProblem loaded={failed} role="alert">
          Your courses can't be shown.
        </ReadProblem>
      )}
      {connection && followed.data ? (
        <CoursesPage courses={followed.data} connection={connection} isArrival={hasJustChosen || isBack} />
      ) : (
        <div className="page">
          <title>Courses - Project COM</title>
          <header className="page-head">
            <h1>Courses</h1>
          </header>
          {(canvas.loading || followed.loading) && (
            <div className="column" role="status" aria-label="Loading your courses">
              <div className="waiting" />
            </div>
          )}
        </div>
      )}
    </>
  );
}
