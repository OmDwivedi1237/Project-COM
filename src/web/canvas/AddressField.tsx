import { type RefObject, useId } from "react";
import { ChangeProblem } from "../settings/use-change.tsx";

type Props = {
  field?: RefObject<HTMLInputElement | null>;
  value: string;
  onChange: (address: string) => void;
  problem: string;
  /** While an answer about this address is awaited. */
  isBusy: boolean;
};

export function AddressField({ field, value, onChange, problem, isBusy }: Props) {
  const id = useId();
  return (
    <div className="field">
      <label htmlFor={id}>Address of your school's Canvas</label>
      <input
        className="input"
        id={id}
        ref={field}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        readOnly={isBusy}
        placeholder="school.instructure.com"
        inputMode="url"
        autoComplete="off"
        autoCapitalize="off"
        spellCheck={false}
        aria-describedby={`${id}-help ${id}-problem`}
        aria-invalid={problem ? true : undefined}
      />
      <p id={`${id}-help`}>Copy it from the address bar of your browser while Canvas is open.</p>
      <ChangeProblem words={problem} id={`${id}-problem`} />
    </div>
  );
}
