import { isTauri } from "@tauri-apps/api/core";
import { Component, type ReactNode } from "react";
import { Problem } from "./Problem.tsx";
import { TitleBar } from "./TitleBar.tsx";

/** Without it an error while drawing would empty the page, and with it the only Close button of the window. */
export class ErrorBoundary extends Component<{ children: ReactNode }, { isBroken: boolean }> {
  override state = { isBroken: false };

  static getDerivedStateFromError() {
    return { isBroken: true };
  }

  override render() {
    if (!this.state.isBroken) return this.props.children;
    return (
      <>
        {isTauri() && <TitleBar />}
        <main>
          <Problem role="alert">
            <span>This screen stopped working.</span>
            <button type="button" className="button" onClick={() => window.location.reload()}>
              Load again
            </button>
          </Problem>
        </main>
      </>
    );
  }
}
