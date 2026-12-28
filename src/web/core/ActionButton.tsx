import { type ReactNode, useState } from "react";

type Props = {
  children: ReactNode;
  /** Shown while it runs. */
  busyWords?: string;
  /** Tells its own errors. */
  onPress: () => Promise<void>;
};

/** A button for something that takes a moment. Until it is done, it says so and can't be pressed again. */
export function ActionButton({ children, busyWords = "Saving...", onPress }: Props) {
  const [isBusy, setIsBusy] = useState(false);

  const press = async () => {
    if (isBusy) return;
    setIsBusy(true);
    try {
      await onPress();
    } finally {
      setIsBusy(false);
    }
  };

  return (
    <button type="button" className="button" aria-disabled={isBusy || undefined} onClick={press}>
      {isBusy ? busyWords : children}
    </button>
  );
}
