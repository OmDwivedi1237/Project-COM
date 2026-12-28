import { type ComponentProps, useLayoutEffect, useRef } from "react";
import { ActionButton } from "./ActionButton.tsx";
import { Icon } from "./Icon.tsx";
import { showLocalMoment } from "./show-time.ts";
import { type Loaded, refreshAll } from "./use-api.ts";

/** One thing that is broken, in words. */
export function Problem({ children, ...rest }: ComponentProps<"div">) {
  const place = useRef<HTMLDivElement>(null);
  // Once it is mended, its button goes away. The keyboard goes on from the page and not from nowhere.
  useLayoutEffect(() => {
    const problem = place.current;
    return () => {
      if (problem?.contains(document.activeElement)) problem.closest("main")?.focus();
    };
  }, []);
  return (
    <div className="problem" ref={place} {...rest}>
      <Icon name="alert" />
      {children}
    </div>
  );
}

type ReadProblemProps = ComponentProps<"div"> & { loaded: Loaded<unknown> };

/** Something couldn't be read: why, how old the data on the screen is, and a way to try again. */
export function ReadProblem({ loaded, children, ...rest }: ReadProblemProps) {
  return (
    <Problem {...rest}>
      <span>
        {children} {loaded.error} {loaded.loadedAt && <Age at={loaded.loadedAt} />}
      </span>
      <ActionButton busyWords="Trying..." onPress={refreshAll}>
        Try again
      </ActionButton>
    </Problem>
  );
}

function Age({ at }: { at: Date }) {
  return (
    <>
      Showing data from <time dateTime={at.toISOString()}>{showLocalMoment(at)}</time>.
    </>
  );
}
