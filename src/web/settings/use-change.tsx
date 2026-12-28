import { type ReactNode, type RefObject, useState } from "react";
import type { ErrorCode } from "../api-types/ErrorCode.ts";
import { changeApi, explain, Refusal } from "../core/call-api.ts";
import { Icon } from "../core/Icon.tsx";
import { refreshAll } from "../core/use-api.ts";

/** `undefined`: nobody knows whether it happened. */
export type Outcome = "done" | ErrorCode | undefined;

/** What the buttons of one place in Settings do: change something, say how it went, and read the screen again. */
export function useChange() {
  const [problem, setProblem] = useState("");
  const [outcome, setOutcome] = useState<Outcome>();
  const [result, setResult] = useState("");
  const [isBusy, setIsBusy] = useState(false);

  const clear = () => {
    setProblem("");
    setResult("");
  };

  /** `after` runs only if it worked. Words that depend on the answer come from a function. */
  const change = async (
    path: string,
    body: object,
    words: string | ((answer: Response) => Promise<string>),
    after?: () => void,
  ) => {
    let outcome: Outcome = "done";
    clear();
    setIsBusy(true);
    try {
      const answer = await changeApi(path, body);
      setResult(typeof words === "string" ? words : await words(answer));
      after?.();
    } catch (error) {
      outcome = error instanceof Refusal ? error.code : undefined;
      setProblem(explain(error));
    }
    setOutcome(outcome);
    await refreshAll();
    setIsBusy(false);
    return outcome;
  };
  return { problem, outcome, result, isBusy, change, clear };
}

/** The same for a row with a button that opens a part below it. `heading` is that of the section. */
export function useRowWithPart(heading: RefObject<HTMLElement | null>) {
  const row = useChange();
  const [isOpen, setIsOpen] = useState(false);
  /** The button that was pressed goes away with the part, so the keyboard goes on from the heading. */
  const close = () => {
    setIsOpen(false);
    heading.current?.focus();
  };
  const cancel = () => {
    row.clear();
    close();
  };
  const open = () => setIsOpen(true);
  const toggle = () => {
    row.clear();
    setIsOpen(!isOpen);
  };
  return { ...row, isOpen, open, close, cancel, toggle };
}

export type Row = ReturnType<typeof useRowWithPart>;

type RowButtonProps = { isBusy: boolean; isExpanded?: boolean; onPress: () => void; children: ReactNode };

/** Closes or opens a part. Not while its request runs: that goes on, and a closed part would look as if it didn't. */
export function RowButton({ isBusy, isExpanded, onPress, children }: RowButtonProps) {
  return (
    <button
      type="button"
      className="button"
      aria-disabled={isBusy || undefined}
      aria-expanded={isExpanded}
      onClick={() => isBusy || onPress()}
    >
      {children}
    </button>
  );
}

export function ChangeProblem({ words, id }: { words: string; id?: string }) {
  return (
    words && (
      <p className="field-error" role="alert" id={id}>
        <Icon name="alert" />
        <span>{words}</span>
      </p>
    )
  );
}

/** How it went, below the row. While a part is open, the part itself tells what went wrong. */
export function RowAnswer({ problem, result, isOpen }: { problem: string; result: string; isOpen?: boolean }) {
  return (
    <>
      {!isOpen && <ChangeProblem words={problem} />}
      <p role="status">{result}</p>
    </>
  );
}

/** For the first thing in a part that has just opened. Not made anew at each drawing, so it runs only once. */
export const focusOnce = (part: HTMLElement | null) => part?.focus();
