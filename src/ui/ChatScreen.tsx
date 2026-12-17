import { useEffect, useRef, useState } from "react";
import { useApp } from "./AppContext";
import { addChat, clearChat, listChat, type ChatRow } from "../db/repo";
import { askAssistant, buildContext } from "../chat/chat";
import { executeChatAction } from "../chat/execute";
import { llmConfig } from "../app/actions";
import { llmReady } from "../lib/config";

const EXAMPLES = ["I skipped my chem lecture yesterday", "What's due this week?", "Re-plan my week", "What should I study tonight?"];

export function ChatScreen() {
  const { db, cfg, version, bump, toast } = useApp();
  const [rows, setRows] = useState<ChatRow[]>([]);
  const [text, setText] = useState("");
  const [thinking, setThinking] = useState(false);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => { void listChat(db).then(setRows); }, [db, version]);
  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [rows, thinking]);

  const send = async (msg: string) => {
    const q = msg.trim();
    if (!q || thinking) return;
    setText("");
    setThinking(true);
    try {
      const history = rows.map((r) => ({ role: r.role, content: r.content }));
      await addChat(db, "user", q);
      setRows(await listChat(db));
      const ctx = await buildContext(db);
      const res = await askAssistant(llmConfig(cfg), ctx, history, q);
      let reply = res.reply || "(no reply)";
      if (res.action) reply += `\n\n${await executeChatAction(db, cfg, res.action)}`;
      await addChat(db, "assistant", reply);
    } catch (e) {
      toast((e as Error).message, "error");
    } finally {
      setThinking(false);
      bump();
    }
  };

  if (!llmReady(cfg)) return <div className="notice">Set up an AI model in <b>Setup → AI model</b> to chat.</div>;
  return (
    <div className="chat">
      <div className="messages">
        {!rows.length && (
          <div className="hint center">
            Ask about deadlines, tell it you missed a class, or ask it to re-plan.
            <div className="row wrap center">{EXAMPLES.map((e) => <button key={e} className="small" onClick={() => void send(e)}>{e}</button>)}</div>
          </div>
        )}
        {rows.map((r) => <div key={r.id} className={`msg ${r.role}`}>{r.content}</div>)}
        {thinking && <div className="msg assistant thinking">Thinking…</div>}
        <div ref={endRef} />
      </div>
      <form className="composer" onSubmit={(e) => { e.preventDefault(); void send(text); }}>
        <input value={text} onChange={(e) => setText(e.target.value)} placeholder="Message your study assistant…" autoFocus />
        <button className="primary" disabled={thinking || !text.trim()}>Send</button>
        <button type="button" className="small" onClick={async () => { await clearChat(db); bump(); }}>Clear</button>
      </form>
    </div>
  );
}
