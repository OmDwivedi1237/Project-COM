import { useRef, useState } from "react";
import type { PhoneLogin } from "../api-types/PhoneLogin.ts";
import type { PhoneState } from "../api-types/PhoneState.ts";
import { ActionButton } from "../core/ActionButton.tsx";
import { changeApi, explain } from "../core/call-api.ts";
import { Icon } from "../core/Icon.tsx";
import { OutsideLink } from "../core/OutsideLink.tsx";
import { refreshAll } from "../core/use-api.ts";

const TAILSCALE_DEVICES = "https://login.tailscale.com/admin/machines";

export function PhoneSettings({ phone }: { phone: PhoneState }) {
  const heading = useRef<HTMLHeadingElement>(null);
  const [problem, setProblem] = useState("");
  const [result, setResult] = useState("");
  const { is_on, approved, waiting } = phone;

  const change = async (path: string, body: object, words: string, isRowGone = false) => {
    setProblem("");
    setResult("");
    try {
      await changeApi(path, body);
      setResult(words);
      // The button goes away together with its row, so the keyboard goes on from the heading.
      if (isRowGone) heading.current?.focus();
    } catch (error) {
      setProblem(explain(error));
    }
    await refreshAll();
  };
  const answer = (how: "allow" | "refuse", { login, host }: PhoneLogin, words: string) =>
    change(`/api/settings/phone/${how}`, { login, host }, words, true);

  return (
    <section aria-labelledby="phone-title">
      <h2 id="phone-title" ref={heading} tabIndex={-1}>
        Phone
      </h2>
      {problem && (
        <p className="field-error" role="alert">
          <Icon name="alert" />
          {problem}
        </p>
      )}
      <ul className="rows">
        <li>
          <div>
            <b>Phone access</b>
            <small>{is_on ? "On" : "Off"}</small>
          </div>
          <ActionButton
            onPress={() =>
              change("/api/settings/phone", { is_on: !is_on }, is_on ? "Phone access is off." : "Phone access is on.")
            }
          >
            {is_on ? "Turn off" : "Turn on"}
          </ActionButton>
        </li>
        {approved && (
          <li>
            <div>
              <b>{approved.login}</b>
              <small>Allowed, at {approved.host}</small>
            </div>
            <ActionButton onPress={() => answer("refuse", approved, `${approved.login} has no access.`)}>
              Remove access<span className="sr-only"> for {approved.login}</span>
            </ActionButton>
          </li>
        )}
        {waiting.map((visitor) => (
          <li key={visitor.login}>
            <div>
              <b>{visitor.login} wants access</b>
              <small>
                At {visitor.host}.
                {approved && approved.login !== visitor.login && ` If you allow it, ${approved.login} loses access.`}
              </small>
            </div>
            <div className="actions">
              <ActionButton onPress={() => answer("allow", visitor, `${visitor.login} is allowed.`)}>
                Allow<span className="sr-only"> {visitor.login}</span>
              </ActionButton>
              <ActionButton onPress={() => answer("refuse", visitor, `${visitor.login} is refused.`)}>
                Refuse<span className="sr-only"> {visitor.login}</span>
              </ActionButton>
            </div>
          </li>
        ))}
      </ul>
      {is_on && !approved && waiting.length === 0 && (
        <p>
          No phone has asked yet. Open this PC's Tailscale address on your phone, and within a minute you can allow it
          here.
        </p>
      )}
      <p className="soft">
        Any device that is signed in to Tailscale with the login you allow gets in. If you lose your phone, remove it
        from <OutsideLink href={TAILSCALE_DEVICES}>your devices at Tailscale</OutsideLink>. Allowing a second login
        replaces the first. While phone access is on, another program on this PC could pretend to be your phone.
      </p>
      <p className="sr-only" role="status">
        {result}
      </p>
    </section>
  );
}
