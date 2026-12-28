import { type RefObject, useEffect, useRef, useState } from "react";
import type { CanvasAddress } from "../api-types/CanvasAddress.ts";
import type { CanvasConnection } from "../api-types/CanvasConnection.ts";
import type { CanvasInfo } from "../api-types/CanvasInfo.ts";
import { useCaller } from "../core/caller.ts";
import { Icon } from "../core/Icon.tsx";
import { OutsideLink } from "../core/OutsideLink.tsx";
import { showDate } from "../core/show-time.ts";
import { useApi } from "../core/use-api.ts";
import { Moment } from "../settings/BackupSettings.tsx";
import { type Row, RowAnswer, RowButton, useRowWithPart } from "../settings/use-change.tsx";
import { AddressField } from "./AddressField.tsx";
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
        <ReplaceToken connection={data.connection} info={data} heading={heading} />
      </ul>
    </section>
  );
}

type Props = { connection: CanvasConnection; info: CanvasInfo; heading: RefObject<HTMLHeadingElement | null> };

function ReplaceToken({ connection, info, heading }: Props) {
  const isWindow = useCaller() === "window";
  const row = useRowWithPart(heading);
  const { address, needs_address, expires_on, last_ok_at, problem } = connection;
  return (
    <li>
      <div>
        <b>Login</b>
        {problem && (
          <small className="urgent">
            <Icon name="alert" />
            <span>{problem}</span>
          </small>
        )}
        {/* An address that nothing confirms isn't shown, or the student would type what stands here. */}
        {address && !needs_address && (
          <small>
            <span>
              {problem ? "For" : "Connected to"} {address.host}
              {last_ok_at && (
                <>
                  , last read <Moment at={last_ok_at} />
                </>
              )}
            </span>
          </small>
        )}
        {expires_on && <small>The token expires on {showDate(expires_on)}</small>}
        {!isWindow && address && <small>Replace it in the app on your PC</small>}
      </div>
      {isWindow && address && (
        <RowButton isBusy={row.isBusy} isExpanded={row.isOpen} onPress={row.toggle}>
          Replace token
        </RowButton>
      )}
      <RowAnswer {...row} />
      {row.isOpen && address && <NewTokenPart row={row} address={address} connection={connection} info={info} />}
    </li>
  );
}

type PartProps = { row: Row; address: CanvasAddress; connection: CanvasConnection; info: CanvasInfo };

function NewTokenPart({ row, address, connection, info }: PartProps) {
  const { needs_address, problem, expires_on } = connection;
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
  const doesOldOneWork = !problem && expires_on && expires_on >= info.first_expiry;
  return (
    <div className="fields">
      {needs_address ? (
        <p>
          Open your school's Canvas yourself, make a token there with "New Access Token", then paste it here. This PC
          has no token for the saved address, so the app compares it with the one that you type.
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
