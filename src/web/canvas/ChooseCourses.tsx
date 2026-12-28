import { useCallback, useEffect, useId, useState } from "react";
import { Link } from "react-router";
import type { Course } from "../api-types/Course.ts";
import type { CourseChoice } from "../api-types/CourseChoice.ts";
import type { CoursesRead } from "../api-types/CoursesRead.ts";
import { ActionButton } from "../core/ActionButton.tsx";
import { changeApi, explain } from "../core/call-api.ts";
import { ReadProblem } from "../core/Problem.tsx";
import { refreshAll, useApi } from "../core/use-api.ts";
import { ChangeProblem, focusOnce, useChange } from "../settings/use-change.tsx";
import { CourseDot } from "./CourseDot.tsx";

/** `LONGEST_SHORT_NAME` of the engine. */
const LONGEST_SHORT_NAME = 40;

/** What the link back says to the page. */
export const BACK = "back";

type Choices = Record<string, CourseChoice>;

type Props = {
  greeting?: string | undefined;
  /** The first choice. Without it there is a page to go back to. */
  onChosen?: () => void;
};

export function ChooseCourses({ greeting, onChosen }: Props) {
  const courses = useApi<Course[]>("/api/courses");
  const [isOlderShown, setIsOlderShown] = useState(false);
  const reading = useCanvasRead(false, true);
  const readingOlder = useCanvasRead(true, isOlderShown);
  const [changed, setChanged] = useState<Choices>({});
  const saving = useChange();

  const all = courses.data ?? [];
  const older = all.filter((course) => course.is_older);
  const current = all.filter((course) => !course.is_older);
  const find = (course: Course): CourseChoice =>
    changed[course.id] ?? { id: course.id, is_followed: course.is_ticked, short_name: course.short_name };
  const choose = (choice: CourseChoice) => {
    saving.clear();
    setChanged({ ...changed, [choice.id]: choice });
  };
  // A suggestion that wasn't touched and has no tick stays a suggestion, because it can be another one next month.
  const unsaved = all.filter((course) => changed[course.id] || (course.is_ticked && !course.is_chosen)).map(find);

  const save = async () => {
    const count = all.filter((course) => find(course).is_followed).length;
    let isSaved = false;
    await saving.change("/api/courses", unsaved, `Saved. The app follows ${count} ${name(count)}.`, () => {
      isSaved = true;
      onChosen?.();
    });
    if (!isSaved) return;
    // Else the first courses would wait a minute for it. If it can't start now, it begins by itself then.
    await changeApi("/api/canvas/sync", {}).catch(() => undefined);
    await refreshAll();
    // Only now, when the saved ones were read, and not what was changed in the meantime.
    setChanged((now) => Object.fromEntries(Object.entries(now).filter(([, it]) => !unsaved.includes(it))));
  };

  const show = (course: Course) => (
    <CourseRow key={course.id} course={course} choice={find(course)} onChoose={choose} />
  );
  return (
    <>
      {courses.error && (
        <ReadProblem loaded={courses} role="alert">
          Your courses can't be read.
        </ReadProblem>
      )}
      <div className="page">
        <title>Choose courses - Project COM</title>
        <header className="page-head">
          <div>
            <h1 ref={focusOnce} tabIndex={-1}>
              {greeting ?? "Choose courses"}
            </h1>
            <p>Tick the courses that the app follows. You can change the short name that stands in lists and plans.</p>
          </div>
          {!onChosen && (
            <Link className="button" to="/courses" state={BACK}>
              Back to your courses
            </Link>
          )}
        </header>
        <div className="column">
          <section aria-label="Your courses">
            <ul className="rows">{current.map(show)}</ul>
            <ReadState reading={reading} isEmpty={!current.length} words={CURRENT} />
          </section>
          <section aria-label="Older courses">
            <button
              type="button"
              className="button"
              aria-expanded={isOlderShown}
              onClick={() => setIsOlderShown(!isOlderShown)}
            >
              {isOlderShown ? "Hide" : "Show"} {older.length || ""} older {name(older.length)}
            </button>
            {isOlderShown && (
              <>
                <ReadState reading={readingOlder} isEmpty={!older.length} words={OLDER} />
                <ul className="rows">{older.map(show)}</ul>
              </>
            )}
          </section>
          {all.length > 0 && (
            <div className="save-bar">
              <ActionButton isMain isOff={!unsaved.length} onPress={save}>
                Save courses
              </ActionButton>
              <ChangeProblem words={saving.problem} />
              <p role="status">{saving.result || (unsaved.length > 0 && !saving.problem && "Not saved yet.")}</p>
            </div>
          )}
        </div>
      </div>
    </>
  );
}

const name = (count: number) => (count === 1 ? "course" : "courses");

type CanvasRead = { state?: CoursesRead; problem: string };

/** Asks Canvas for one of the two lists as soon as it is wanted. What is stored shows meanwhile. */
function useCanvasRead(older: boolean, isWanted: boolean): CanvasRead & { ask: () => Promise<void> } {
  const [read, setRead] = useState<CanvasRead>({ problem: "" });
  const ask = useCallback(async () => {
    setRead({ problem: "" });
    const result = await changeApi("/api/courses/read", { older }).then(
      async (answer) => ({ state: await answer.json(), problem: "" }),
      (error: unknown) => ({ problem: explain(error) }),
    );
    await refreshAll();
    setRead(result);
  }, [older]);
  useEffect(() => {
    if (isWanted) ask();
  }, [ask, isWanted]);
  return { ...read, ask };
}

const CURRENT = {
  asking: "Asking Canvas for your courses...",
  unreadable: "that it can't show yet. Often the school opens them when the term starts.",
  none: "Canvas lists no courses for you right now.",
};
const OLDER = {
  asking: "Asking Canvas for your older courses...",
  unreadable: "from before that it can't show any more.",
  none: "Canvas lists no older courses.",
};

type ReadStateProps = { reading: ReturnType<typeof useCanvasRead>; isEmpty: boolean; words: typeof CURRENT };

function ReadState({ reading, isEmpty, words }: ReadStateProps) {
  const { state, problem, ask } = reading;
  if (problem) {
    return (
      <>
        <ChangeProblem words={problem} />
        <div className="actions">
          <ActionButton busyWords="Asking Canvas..." onPress={ask}>
            Try again
          </ActionButton>
        </div>
      </>
    );
  }
  if (!state) return <p role="status">{words.asking}</p>;
  if (state.unreadable > 0) {
    return (
      <p>
        Canvas has {state.unreadable} more {name(state.unreadable)} {words.unreadable}
      </p>
    );
  }
  return isEmpty && <p>{words.none}</p>;
}

type RowProps = { course: Course; choice: CourseChoice; onChoose: (choice: CourseChoice) => void };

function CourseRow({ course, choice, onChoose }: RowProps) {
  const id = useId();
  const problem = choice.is_followed && !choice.short_name.trim() ? "Enter a short name." : "";
  return (
    <li>
      <div>
        <label className="check-line">
          <input
            className="check"
            type="checkbox"
            checked={choice.is_followed}
            onChange={(event) => onChoose({ ...choice, is_followed: event.target.checked })}
          />
          <span>
            <b>
              <CourseDot color={course.color} /> {course.name}
            </b>
            <small>{[course.term_name, course.reason].filter(Boolean).join(", ")}</small>
          </span>
        </label>
      </div>
      {choice.is_followed && (
        <input
          className="input short-name"
          aria-label={`Short name of ${course.name}`}
          value={choice.short_name}
          onChange={(event) => onChoose({ ...choice, short_name: event.target.value })}
          maxLength={LONGEST_SHORT_NAME}
          aria-describedby={id}
          aria-invalid={problem ? true : undefined}
        />
      )}
      <ChangeProblem words={problem} id={id} />
    </li>
  );
}
