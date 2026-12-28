import { Link } from "react-router";
import type { CanvasConnection } from "../api-types/CanvasConnection.ts";
import { useCaller } from "../core/caller.ts";
import { OutsideLink } from "../core/OutsideLink.tsx";
import { Problem } from "../core/Problem.tsx";
import { ChangeProblem, RowButton, useChange } from "../settings/use-change.tsx";

/** What `ReplaceToken` looks for when Settings opens. */
export const OPENS_TOKEN = { opensToken: true };

/** What is wrong with Canvas, and the one thing that helps. A token is replaced on the PC only. */
export function CanvasProblem({ connection }: { connection: CanvasConnection }) {
  const isWindow = useCaller() === "window";
  const { words, needs_token, needs_address, address, is_syncing } = connection;
  return (
    <Problem>
      <span>
        {words}
        {needs_token && !isWindow && " Replace it in the app on your PC."}
        {/* An address that nothing confirms isn't linked. */}
        {needs_token && address && !needs_address && (
          <>
            {" "}
            <OutsideLink href={address.token_page}>Get a new token in Canvas</OutsideLink>
          </>
        )}
      </span>
      {!needs_token && <SyncNow isSyncing={is_syncing} />}
      {needs_token && isWindow && address && (
        <Link className="button" to="/settings" state={OPENS_TOKEN}>
          Replace token
        </Link>
      )}
    </Problem>
  );
}

export function SyncNow({ isSyncing }: { isSyncing: boolean }) {
  const { problem, isBusy, change } = useChange();
  return (
    <>
      <RowButton isBusy={isBusy || isSyncing} onPress={() => change("/api/canvas/sync", {}, "")}>
        {isBusy || isSyncing ? "Syncing..." : "Sync now"}
      </RowButton>
      <ChangeProblem words={problem} />
    </>
  );
}
