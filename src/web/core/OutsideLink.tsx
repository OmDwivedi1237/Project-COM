import { type MouseEvent, type ReactNode, useState } from "react";
import { changeApi, explain } from "./call-api.ts";
import { useCaller } from "./caller.ts";
import { Icon } from "./Icon.tsx";

/** A link to a website. The window never goes there itself: the app opens it in the student's browser. */
export function OutsideLink({ href, children }: { href: string; children: ReactNode }) {
  const caller = useCaller();
  const [problem, setProblem] = useState("");

  if (caller === "phone") {
    return (
      <a href={href} rel="noopener noreferrer">
        {children}
      </a>
    );
  }

  const openInBrowser = async (event: MouseEvent) => {
    event.preventDefault();
    setProblem("");
    try {
      await changeApi("/api/open", { url: href });
    } catch (error) {
      setProblem(explain(error));
    }
  };
  return (
    <>
      <a href={href} onClick={openInBrowser}>
        {children}
      </a>
      {problem && (
        <>
          {" "}
          <strong className="urgent" role="alert">
            <Icon name="alert" /> {problem}
          </strong>
        </>
      )}
    </>
  );
}
