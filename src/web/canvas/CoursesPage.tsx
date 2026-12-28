import { useId, useState } from "react";
import { Link } from "react-router";
import type { CanvasConnection } from "../api-types/CanvasConnection.ts";
import type { FollowedCourse } from "../api-types/FollowedCourse.ts";
import type { ListedFile } from "../api-types/ListedFile.ts";
import type { SavedCopy } from "../api-types/SavedCopy.ts";
import { ActionButton } from "../core/ActionButton.tsx";
import { useCaller } from "../core/caller.ts";
import { OutsideLink } from "../core/OutsideLink.tsx";
import { showLocalMoment } from "../core/show-time.ts";
import { focusOnce, RowAnswer, useChange } from "../settings/use-change.tsx";
import { SyncNow } from "./CanvasProblem.tsx";
import { CourseDot } from "./CourseDot.tsx";

const FIRST_CHANGES = 5;

type Props = {
  courses: FollowedCourse[];
  connection: CanvasConnection;
  /** The student comes from choosing them, so the keyboard goes on from here. */
  isArrival: boolean;
};

export function CoursesPage({ courses, connection, isArrival }: Props) {
  const { is_problem, needs_token, is_syncing } = connection;
  return (
    <div className="page">
      <title>Courses - Project COM</title>
      <header className="page-head">
        <div>
          <h1 ref={isArrival ? focusOnce : undefined} tabIndex={-1}>
            Courses
          </h1>
          <p>What the app has read of them in Canvas, and what has changed there.</p>
        </div>
        <div className="actions">
          {/* The line about a problem has this button already. */}
          {(!is_problem || needs_token) && <SyncNow isSyncing={is_syncing} />}
          <Link className="button" to="/courses/choose">
            Choose courses
          </Link>
        </div>
      </header>
      <div className="column">
        {courses.map((course) => (
          <CourseSection key={course.id} course={course} isSyncing={is_syncing} />
        ))}
      </div>
    </div>
  );
}

function CourseSection({ course, isSyncing }: { course: FollowedCourse; isSyncing: boolean }) {
  const id = useId();
  return (
    <section className="followed" aria-labelledby={id}>
      <h2 id={id}>
        <CourseDot color={course.color} /> {course.name}
      </h2>
      <p>
        {course.read_at ? (
          <>
            {course.content || (course.gaps.length ? "Nothing found so far" : "Nothing was found in it")}. Read{" "}
            <time dateTime={course.read_at}>{showLocalMoment(course.read_at)}</time>.
          </>
        ) : isSyncing ? (
          "The first sync is under way. What it finds shows up here."
        ) : (
          "Not read yet."
        )}
      </p>
      {course.gaps.map((gap) => (
        <p key={gap}>{gap}</p>
      ))}
      <Changes course={course} />
      <Files course={course} />
    </section>
  );
}

function Changes({ course: { changes, short_name } }: { course: FollowedCourse }) {
  const [isAllShown, setIsAllShown] = useState(false);
  if (!changes.length) return null;
  const shown = isAllShown ? changes : changes.slice(0, FIRST_CHANGES);
  return (
    <>
      <ul className="rows" aria-label="Recent changes">
        {shown.map((change, index) => (
          // The rows have no state, and two changes can have the same words.
          // biome-ignore lint/suspicious/noArrayIndexKey: see above
          <li key={index}>
            <div>
              <b>{change.title ?? change.words}</b>
              {change.title && <small>{change.words}</small>}
            </div>
            <span className="soft">
              Seen <time dateTime={change.at}>{showLocalMoment(change.at)}</time>
            </span>
          </li>
        ))}
      </ul>
      {changes.length > FIRST_CHANGES && (
        <button type="button" className="button" aria-expanded={isAllShown} onClick={() => setIsAllShown(!isAllShown)}>
          {isAllShown ? "Show fewer changes" : `Show the last ${changes.length} changes`}
          <span className="sr-only"> of {short_name}</span>
        </button>
      )}
    </>
  );
}

function Files({ course: { files, short_name } }: { course: FollowedCourse }) {
  const [isShown, setIsShown] = useState(false);
  if (!files.length) return null;
  // The sentence above doesn't count what was removed either.
  const removed = files.filter((file) => file.is_removed).length;
  const kept = files.length - removed;
  return (
    <>
      <button type="button" className="button" aria-expanded={isShown} onClick={() => setIsShown(!isShown)}>
        {isShown ? "Hide" : "Show"} {kept} {kept === 1 ? "file" : "files"}
        {removed > 0 && ` and ${removed} removed`}
        <span className="sr-only"> of {short_name}</span>
      </button>
      {isShown && (
        <ul className="rows" aria-label="Files">
          {files.map((file) => (
            <FileRow key={file.id} file={file} />
          ))}
        </ul>
      )}
    </>
  );
}

function FileRow({ file }: { file: ListedFile }) {
  const isWindow = useCaller() === "window";
  const { problem, result, change } = useChange();
  const save = () =>
    change(`/api/files/${file.id}/save`, {}, async (answer) => {
      const { name }: SavedCopy = await answer.json();
      return `Saved as ${name} in the folder that has just opened.`;
    });
  return (
    <li>
      <div>
        <b>{file.name}</b>
        {file.note && <small>{file.note}</small>}
      </div>
      <div className="actions">
        {file.web_url && (
          <OutsideLink href={file.web_url}>
            Open<span className="sr-only"> {file.name}</span> in Canvas
          </OutsideLink>
        )}
        {isWindow && file.can_be_saved && (
          <ActionButton onPress={save}>
            Save a copy<span className="sr-only"> of {file.name}</span>
          </ActionButton>
        )}
      </div>
      <RowAnswer problem={problem} result={result} />
    </li>
  );
}
