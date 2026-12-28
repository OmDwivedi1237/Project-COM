import { useId, useRef, useState } from "react";
import type { CanvasAddress } from "../api-types/CanvasAddress.ts";
import type { CanvasInfo } from "../api-types/CanvasInfo.ts";
import type { Connected } from "../api-types/Connected.ts";
import type { Settings } from "../api-types/Settings.ts";
import { ActionButton } from "../core/ActionButton.tsx";
import { useCaller } from "../core/caller.ts";
import { useApi } from "../core/use-api.ts";
import { Restore } from "../settings/BackupSettings.tsx";
import { RowAnswer, useChange } from "../settings/use-change.tsx";
import { AddressField } from "./AddressField.tsx";
import drawing from "./steps/new-token.svg?no-inline";
import { TokenFields } from "./TokenFields.tsx";

type Props = { info: CanvasInfo; onConnected: (name: string | null) => void };

export function ConnectPage({ info, onConnected }: Props) {
  const isWindow = useCaller() === "window";
  return (
    <div className="page connect">
      <title>Connect Canvas - Project COM</title>
      <header className="page-head">
        <div>
          <h1>Connect Canvas</h1>
          <p>
            {isWindow
              ? "The app reads your courses, due dates and files there. It never changes anything in Canvas."
              : "This is done in the app on your PC. After that, your courses are here too."}
          </p>
        </div>
      </header>
      {isWindow && (
        <div className="split">
          <Steps info={info} onConnected={onConnected} />
          <RestoreInstead />
        </div>
      )}
    </div>
  );
}

function Steps({ info, onConnected }: Props) {
  const [typed, setTyped] = useState("");
  const [checked, setChecked] = useState<CanvasAddress>();
  const checking = useChange();
  const opening = useChange();
  const connecting = useChange();
  const token = useRef<HTMLInputElement>(null);
  const id = useId();

  const type = (address: string) => {
    setTyped(address);
    setChecked(undefined);
    checking.clear();
  };
  const check = () =>
    checking.change("/api/canvas/check-address", { address: typed }, async (answer) => {
      const found: CanvasAddress = await answer.json();
      setChecked(found);
      return `Canvas answers at ${found.host}.`;
    });
  const connect = (token: string, expires_on: string) =>
    connecting.change("/api/canvas/connect", { address: checked?.origin, token, expires_on }, async (answer) => {
      const { name }: Connected = await answer.json();
      onConnected(name);
      return "Canvas is connected.";
    });

  return (
    <div className="column">
      <section aria-labelledby={`${id}-1`}>
        <h2 id={`${id}-1`}>1. Find your school's Canvas</h2>
        <form className="fields" onSubmit={(event) => event.preventDefault()}>
          <AddressField value={typed} onChange={type} problem={checking.problem} isBusy={checking.isBusy} />
          <div className="actions">
            <ActionButton busyWords="Checking..." isSubmit isOff={connecting.isBusy} onPress={check}>
              Check the address
            </ActionButton>
          </div>
          <p role="status">{checking.result}</p>
        </form>
      </section>
      <section aria-labelledby={`${id}-2`}>
        <h2 id={`${id}-2`}>2. Make a token there</h2>
        <p>
          In Canvas, open Account, then Settings, and press "New Access Token". Name it after this app and choose the
          latest day it offers. Canvas shows the token only once, so copy it at once and paste it here.
        </p>
        <svg className="step-drawing" viewBox="0 0 480 148" aria-hidden="true">
          <use href={`${drawing}#drawing`} />
        </svg>
        <div className="actions">
          <ActionButton
            busyWords="Opening..."
            isOff={!checked}
            onPress={() =>
              opening.change("/api/open", { url: checked?.token_page }, "The page is open in your browser.")
            }
          >
            Open that page in Canvas
          </ActionButton>
        </div>
        <RowAnswer problem={opening.problem} result={checked ? opening.result : "Check the address first."} />
        <TokenFields
          field={token}
          info={info}
          problem={connecting.problem}
          action="Connect"
          isOff={!checked || checking.isBusy}
          onSend={connect}
        >
          {!checked && <p>First check the address in step 1.</p>}
        </TokenFields>
      </section>
      <section aria-labelledby={`${id}-3`}>
        <h2 id={`${id}-3`}>3. Choose your courses</h2>
        <p>Once Canvas knows you, your courses stand here, and you say which ones the app follows.</p>
      </section>
    </div>
  );
}

/** For a new PC: with the backup, the courses and the connection come back too. */
function RestoreInstead() {
  const settings = useApi<Settings>("/api/settings");
  const heading = useRef<HTMLHeadingElement>(null);
  const backup = settings.data?.backup;
  return (
    <aside className="side">
      <h2 ref={heading} tabIndex={-1}>
        Used this app before?
      </h2>
      {backup && (
        <ul className="rows">
          <Restore restoredAt={backup.restored_at} oldData={backup.old_data} heading={heading} />
        </ul>
      )}
    </aside>
  );
}
