import { type RefObject, useEffect, useRef, useState } from "react";
import { useLocation } from "react-router";
import type { CanvasAddress } from "../api-types/CanvasAddress.ts";
import type { CanvasConnection } from "../api-types/CanvasConnection.ts";
import type { CanvasInfo } from "../api-types/CanvasInfo.ts";
import { useCaller } from "../core/caller.ts";
import { OutsideLink } from "../core/OutsideLink.tsx";
import { showDate } from "../core/show-time.ts";
import { useApi } from "../core/use-api.ts";
import { type Row, RowAnswer, RowButton, useRowWithPart } from "../settings/use-change.tsx";
import { AddressField } from "./AddressField.tsx";
import { OPENS_TOKEN, SyncNow } from "./CanvasProblem.tsx";
import { TokenFields } from "./TokenFields.tsx";

/** The connection in Settings. Before there is one, the first page of the app makes it. */
export function CanvasSettings() {
  const { data } = useApi<CanvasInfo>("/api/canvas");
  const heading = useRef<HTMLHeadingElement>(null);
  if (!data?.connection) return null;
  return (
    <section aria-labelledby="canvas-title">
      <h2 id="canvas-title" ref={heading} tabIndex={-1}>
        Canvas
      </h2>
      <ul className="rows">
        <LastSync connection={data.connection} />
        <ReplaceToken connection={data.connection} info={data} heading={heading} />
      </ul>
    </section>
  );
}

/** What is wrong stands above the page, on every screen. If its button there is another one, this one syncs. */
function LastSync({ connection }: { connection: CanvasConnection }) {
  const { age, is_problem, needs_token, is_syncing, address } = connection;
  return (
    <li>
      <div>
        <b>Sync</b>
        <small>{age}</small>
      </div>
      {address && (needs_token || !is_problem) && <SyncNow isSyncing={is_syncing} />}
    </li>
  );
}

type Props = { connection: CanvasConnection; info: CanvasInfo; heading: RefObject<HTMLHeadingElement | null> };

function ReplaceToken({ connection, info, heading }: Props) {
  const isWindow = useCaller() === "window";
  const row = useRowWithPart(heading);
  const { address, needs_address, expires_on, state } = connection;
  const location = useLocation();
  // From the status line. Each press has a key of its own.
  // biome-ignore lint/correctness/useExhaustiveDependencies: only a press opens it, not the next drawing.
  useEffect(() => {
    if (location.state?.opensToken === OPENS_TOKEN.opensToken) row.open();
  }, [location.key]);
  if (!address) return null;
  return (
    <li>
      <div>
        <b>Login</b>
        {/* An address that nothing confirms isn't shown, or the student would type what stands here. */}
        {!needs_address && (
          <small>
            <span>
              {state === "expired" ? "For" : "Connected to"} {address.host}
            </span>
          </small>
        )}
        {expires_on && expires_on >= info.first_expiry && state !== "expired" && (
          <small>
            <span>
              The token expires on {showDate(expires_on)}. The app reminds you 7, 3 and 1 days before that, only here in
              the app.
            </span>
          </small>
        )}
        {!isWindow && <small>Replace it in the app on your PC</small>}
      </div>
      {isWindow && (
        <RowButton isBusy={row.isBusy} isExpanded={row.isOpen} onPress={row.toggle}>
          Replace token
        </RowButton>
      )}
      <RowAnswer {...row} />
      {row.isOpen && <NewTokenPart row={row} address={address} connection={connection} info={info} />}
    </li>
  );
}

type PartProps = { row: Row; address: CanvasAddress; connection: CanvasConnection; info: CanvasInfo };

function NewTokenPart({ row, address, connection, info }: PartProps) {
  const { needs_address, state, expires_on } = connection;
  const [typed, setTyped] = useState("");
  const addressField = useRef<HTMLInputElement>(null);
  const token = useRef<HTMLInputElement>(null);
  useEffect(() => (addressField.current ?? token.current)?.focus(), []);
  const isAddressWrong = row.outcome === "wrong_address";
  const replace = async (token: string, expires_on: string) => {
    const body = { address: needs_address ? typed : null, token, expires_on };
    const outcome = await row.change("/api/canvas/token", body, "The new token works.", row.close);
    if (outcome === "wrong_address") addressField.current?.focus();
    return outcome;
  };
  const isLetIn = state === "working" || state === "expiring";
  const doesOldOneWork = isLetIn && expires_on && expires_on >= info.first_expiry;
  return (
    <div className="fields">
      {needs_address ? (
        <p>
          Open your school's Canvas yourself, make a token there with "New Access Token", then paste it here. This PC
          can't confirm the saved address, so the app compares it with the one that you type.
        </p>
      ) : (
        <p>
          Make a new one in <OutsideLink href={address.token_page}>your Canvas settings</OutsideLink> with "New Access
          Token", then paste it here. The app sends it to {address.host} and nowhere else.
          {doesOldOneWork && " The old one works until the new one does."}
        </p>
      )}
      <TokenFields
        field={token}
        info={info}
        problem={isAddressWrong ? "" : row.problem}
        action="Use this token"
        onSend={replace}
        first={
          needs_address && (
            <AddressField
              field={addressField}
              value={typed}
              onChange={setTyped}
              problem={isAddressWrong ? row.problem : ""}
              isBusy={row.isBusy}
            />
          )
        }
      >
        <RowButton isBusy={row.isBusy} onPress={row.cancel}>
          Cancel
        </RowButton>
      </TokenFields>
    </div>
  );
}
