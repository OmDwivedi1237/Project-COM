import { type ReactNode, useState } from "react";

type Props = {
  children: ReactNode;
  /** Shown while it runs. */
  busyWords?: string;
  /** The one main action of the view. */
  isMain?: boolean;
  /** Enter in a field of its form presses it. The form itself sends nothing. */
  isSubmit?: boolean;
  /** While something else in its row runs. */
  isOff?: boolean;
  /** Tells its own errors. */
  onPress: () => Promise<unknown>;
};

/** A button for something that takes a moment. Until it is done, it says so and can't be pressed again. */
export function ActionButton({ children, busyWords = "Saving...", isMain, isSubmit, isOff = false, onPress }: Props) {
  const [isBusy, setIsBusy] = useState(false);

  const press = async () => {
    if (isBusy || isOff) return;
    setIsBusy(true);
    try {
      await onPress();
    } finally {
      setIsBusy(false);
    }
  };

  return (
    <button
      type={isSubmit ? "submit" : "button"}
      className={isMain ? "button button-main" : "button"}
      aria-disabled={isBusy || isOff || undefined}
      onClick={press}
    >
      {isBusy ? busyWords : children}
    </button>
  );
}
