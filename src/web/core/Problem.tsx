import { type ComponentProps, useLayoutEffect, useRef } from "react";
import { ActionButton } from "./ActionButton.tsx";
import { Icon } from "./Icon.tsx";
import { showMoment } from "./show-time.ts";
import { type Loaded, refreshAll } from "./use-api.ts";

/** One thing that is broken, in words. */
export function Problem({ children, ...rest }: ComponentProps<"div">) {
  return (
    <div className="problem" {...rest}>
      <Icon name="alert" />
      {children}
    </div>
  );
}

type ReadProblemProps = ComponentProps<"div"> & { loaded: Loaded<unknown> };

/** Something couldn't be read: why, how old the data on the screen is, and a way to try again. */
export function ReadProblem({ loaded, children, ...rest }: ReadProblemProps) {
  const place = useRef<HTMLDivElement>(null);
  // Once it is read, the button goes away. The keyboard goes on from the page and not from nowhere.
  useLayoutEffect(() => {
    const problem = place.current;
    return () => {
      if (problem?.contains(document.activeElement)) problem.closest("main")?.focus();
    };
  }, []);
  return (
    <Problem ref={place} {...rest}>
      <span>
        {children} {loaded.error} {loaded.loadedAt && <Age at={loaded.loadedAt} />}
      </span>
      <ActionButton busyWords="Trying..." onPress={refreshAll}>
        Try again
      </ActionButton>
    </Problem>
  );
}

/** By the clock of this device, because it is about this device and not about the school. */
function Age({ at }: { at: Date }) {
  const { timeZone } = Intl.DateTimeFormat().resolvedOptions();
  return (
    <>
      Showing data from <time dateTime={at.toISOString()}>{showMoment(at, timeZone)}</time>.
    </>
  );
}
