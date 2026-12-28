import { type ReactNode, type RefObject, useId, useRef, useState } from "react";
import type { CanvasInfo } from "../api-types/CanvasInfo.ts";
import { ActionButton } from "../core/ActionButton.tsx";
import { ChangeProblem, type Outcome } from "../settings/use-change.tsx";

type Props = {
  field: RefObject<HTMLInputElement | null>;
  info: CanvasInfo;
  problem: string;
  action: string;
  isOff?: boolean;
  onSend: (token: string, expiresOn: string) => Promise<Outcome>;
  /** Above the token. */
  first?: ReactNode;
  /** Beside its button. */
  children?: ReactNode;
};

/** Canvas has decided about the token, or it never was one. After anything else it can be sent again. */
const DECIDED: Outcome[] = ["done", "login_refused", "different_canvas_user", "bad_request"];

/** The token stays in the field itself and never in the state of a screen. Canvas shows it only once, so it goes from there
 * only when it is of no more use. */
export function TokenFields({ field, info, problem, action, isOff, onSend, first, children }: Props) {
  const [expiresOn, setExpiresOn] = useState(info.usual_expiry);
  const [dayProblem, setDayProblem] = useState("");
  const day = useRef<HTMLInputElement>(null);
  const id = useId();

  const send = async () => {
    const input = field.current;
    if (!input) return;
    // Before the token leaves the field, because Canvas shows it only once.
    if (expiresOn < info.first_expiry) {
      setDayProblem(
        expiresOn
          ? "The day on which the token expires must be after today."
          : "Enter the day on which the token expires. Canvas shows it.",
      );
      day.current?.focus();
      return;
    }
    const outcome = await onSend(input.value, expiresOn);
    if (DECIDED.includes(outcome)) input.value = "";
    if (outcome !== "wrong_address") input.focus();
  };

  return (
    <form className="fields" onSubmit={(event) => event.preventDefault()}>
      {first}
      <div className="field">
        <label htmlFor={id}>Token</label>
        <input
          className="input"
          id={id}
          ref={field}
          type="password"
          autoComplete="off"
          aria-describedby={`${id}-help ${id}-problem`}
          aria-invalid={problem ? true : undefined}
        />
        <p id={`${id}-help`}>It works like a password. The app keeps it where Windows keeps passwords.</p>
        <ChangeProblem words={problem} id={`${id}-problem`} />
      </div>
      <div className="field">
        <label htmlFor={`${id}-day`}>Expires on</label>
        <input
          className="input"
          id={`${id}-day`}
          ref={day}
          type="date"
          value={expiresOn}
          onChange={(event) => {
            setExpiresOn(event.target.value);
            setDayProblem("");
          }}
          aria-describedby={`${id}-day-help ${id}-day-problem`}
          aria-invalid={dayProblem ? true : undefined}
        />
        <p id={`${id}-day-help`}>
          {expiresOn > info.usual_expiry
            ? "Canvas usually ends a student's token after 30 days. Check that Canvas shows this day too."
            : "The day that you chose in Canvas."}
        </p>
        <ChangeProblem words={dayProblem} id={`${id}-day-problem`} />
      </div>
      <div className="actions">
        <ActionButton busyWords="Asking Canvas..." isMain isSubmit isOff={isOff} onPress={send}>
          {action}
        </ActionButton>
        {children}
      </div>
    </form>
  );
}
