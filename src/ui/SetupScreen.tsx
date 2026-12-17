import { useEffect, useState } from "react";
import { useApp, describeChange } from "./AppContext";
import { getSetting, setSetting } from "../db/repo";
import { setSecret } from "../platform/secrets";
import { afterChange, canvasClient, llmConfig, runSync } from "../app/actions";
import { normalizeBaseUrl } from "../canvas/client";
import { llmChat } from "../llm/provider";
import { ntfyPublish, randomTopic } from "../notify/ntfy";
import { canvasReady, llmReady } from "../lib/config";
import { fmtDateTime, WEEKDAYS } from "../lib/time";
import type { Availability } from "../lib/types";
import { ExtLink } from "./Links";

const LLM_PRESETS = [
  { label: "Ollama (local, free)", baseUrl: "http://localhost:11434/v1", model: "qwen2.5:7b" },
  { label: "OpenAI", baseUrl: "https://api.openai.com/v1", model: "gpt-4o-mini" },
  { label: "OpenRouter", baseUrl: "https://openrouter.ai/api/v1", model: "" },
];

export function SetupScreen() {
  return (
    <div className="setup">
      <CanvasSection />
      <LlmSection />
      <PhoneSection />
      <HoursSection />
    </div>
  );
}

function CanvasSection() {
  const { db, cfg, reloadCfg, run, toast, version } = useApp();
  const [url, setUrl] = useState(cfg.canvasBaseUrl ?? "");
  const [token, setToken] = useState("");
  const [lastSync, setLastSync] = useState<string | null>(null);
  const [progress, setProgress] = useState("");
  useEffect(() => { void getSetting(db, "last_sync").then(setLastSync); }, [db, version]);

  const save = () =>
    run("Saving…", async () => {
      if (!url.trim()) throw new Error("Enter your school's Canvas URL.");
      await setSetting(db, "canvas_base_url", normalizeBaseUrl(url));
      if (token.trim()) await setSecret("canvas_token", token.trim());
      setToken("");
      await reloadCfg();
      toast("Canvas settings saved.");
    });
  const test = () =>
    run("Testing Canvas…", async () => {
      const c = canvasClient(await reloadCfg());
      const [me, courses] = await Promise.all([c.self(), c.courses()]);
      toast(`Connected as ${me.name} · ${courses.length} active course(s): ${courses.map((x) => x.course_code).join(", ")}`);
    });
  const sync = () =>
    run("Syncing Canvas…", async () => {
      const r = await runSync(db, await reloadCfg(), setProgress);
      setProgress("");
      toast(`Synced ${r.sync.courses} courses, ${r.sync.assignments} assignments, ${r.sync.materials} files/links. ${describeChange(r.change)}`);
      for (const w of r.sync.warnings) toast(w, "error");
      if (r.estimates.error) toast(`AI estimates failed, used defaults: ${r.estimates.error}`, "error");
    });

  return (
    <section className="card">
      <h2>1 · Canvas</h2>
      <p className="hint">
        Canvas → Account → Settings → <b>+ New Access Token</b>. The token is stored in your computer's keychain and only ever sent to your Canvas.
      </p>
      <label>Canvas URL<input value={url} onChange={(e) => setUrl(e.target.value)} placeholder="https://canvas.yourschool.edu" /></label>
      <label>
        Access token
        <input type="password" value={token} onChange={(e) => setToken(e.target.value)} placeholder={cfg.canvasToken ? "•••••• saved (type to replace)" : "paste token"} />
      </label>
      <div className="row">
        <button onClick={save}>Save</button>
        <button onClick={test} disabled={!canvasReady(cfg)}>Test connection</button>
        <button className="primary" onClick={sync} disabled={!canvasReady(cfg)}>Sync now</button>
      </div>
      <p className="hint">{progress || (lastSync ? `Last sync: ${fmtDateTime(lastSync)}` : "Never synced.")}</p>
    </section>
  );
}

function LlmSection() {
  const { db, cfg, reloadCfg, run, toast } = useApp();
  const [baseUrl, setBaseUrl] = useState(cfg.llmBaseUrl ?? "");
  const [model, setModel] = useState(cfg.llmModel ?? "");
  const [key, setKey] = useState("");
  const save = () =>
    run("Saving…", async () => {
      await setSetting(db, "llm_base_url", baseUrl.trim());
      await setSetting(db, "llm_model", model.trim());
      if (key.trim()) await setSecret("llm_api_key", key.trim());
      setKey("");
      await reloadCfg();
      toast("AI settings saved.");
    });
  const test = () =>
    run("Asking the model…", async () => {
      const reply = await llmChat(llmConfig(await reloadCfg()), [{ role: "user", content: "Reply with just the word OK." }]);
      toast(`Model replied: ${reply.slice(0, 80)}`);
    });
  return (
    <section className="card">
      <h2>2 · AI model (bring your own)</h2>
      <p className="hint">
        Any OpenAI-compatible endpoint. For fully local + free, install <ExtLink url="https://ollama.com">Ollama</ExtLink> and run{" "}
        <code>ollama pull qwen2.5:7b</code>. Smaller models make more syllabus mistakes — you review everything before it's saved.
      </p>
      <div className="row">
        {LLM_PRESETS.map((p) => (
          <button key={p.label} className="small" onClick={() => { setBaseUrl(p.baseUrl); if (p.model) setModel(p.model); }}>{p.label}</button>
        ))}
      </div>
      <label>Base URL<input value={baseUrl} onChange={(e) => setBaseUrl(e.target.value)} placeholder="http://localhost:11434/v1" /></label>
      <label>Model<input value={model} onChange={(e) => setModel(e.target.value)} placeholder="qwen2.5:7b" /></label>
      <label>
        API key (cloud only)
        <input type="password" value={key} onChange={(e) => setKey(e.target.value)} placeholder={cfg.llmApiKey ? "•••••• saved (type to replace)" : "leave empty for Ollama"} />
      </label>
      <div className="row">
        <button onClick={save}>Save</button>
        <button onClick={test} disabled={!llmReady(cfg)}>Test</button>
      </div>
    </section>
  );
}

function PhoneSection() {
  const { db, cfg, reloadCfg, run, toast } = useApp();
  const [server, setServer] = useState(cfg.ntfyServer);
  const [topic, setTopic] = useState(cfg.ntfyTopic ?? "");
  const save = () =>
    run("Saving…", async () => {
      await setSetting(db, "ntfy_server", server.trim().replace(/\/+$/, "") || "https://ntfy.sh");
      await setSetting(db, "ntfy_topic", topic.trim());
      const c = await reloadCfg();
      toast("Phone settings saved. " + describeChange(await afterChange(db, c)));
    });
  const test = () =>
    run("Sending test…", async () => {
      const c = await reloadCfg();
      if (!c.ntfyTopic) throw new Error("Save a topic first.");
      await ntfyPublish({ server: c.ntfyServer, topic: c.ntfyTopic }, { title: "Project COM", message: "Test notification — you're all set 🎉", tags: ["white_check_mark"] });
      toast("Test sent. Check your phone.");
    });
  return (
    <section className="card">
      <h2>3 · Phone notifications</h2>
      <ol className="hint">
        <li>Install the free <b>ntfy</b> app (iOS App Store / Google Play).</li>
        <li>Tap <b>+</b>, subscribe to the topic below{server !== "https://ntfy.sh" ? <> on server <code>{server}</code></> : null}.</li>
        <li>Study blocks for the next ~3 days are sent ahead of time, so they arrive even with your laptop closed.</li>
      </ol>
      <p className="hint">Anyone who knows the topic name can read it — keep the random one. Messages contain only block titles and times.</p>
      <label>Server<input value={server} onChange={(e) => setServer(e.target.value)} /></label>
      <label>
        Topic
        <div className="row">
          <input value={topic} onChange={(e) => setTopic(e.target.value)} placeholder="click Generate" />
          <button className="small" onClick={() => setTopic(randomTopic())}>Generate</button>
        </div>
      </label>
      <div className="row">
        <button onClick={save}>Save</button>
        <button onClick={test} disabled={!cfg.ntfyTopic}>Send test</button>
      </div>
    </section>
  );
}

function HoursSection() {
  const { db, cfg, reloadCfg, run, toast } = useApp();
  const [av, setAv] = useState<Availability>(cfg.availability);
  const setDay = (d: number, patch: Partial<{ on: boolean; start: string; end: string }>) =>
    setAv((a) => {
      const cur = a.windows[d] ?? { start: "09:00", end: "21:00" };
      const on = patch.on ?? Boolean(a.windows[d]);
      return { ...a, windows: { ...a.windows, [d]: on ? { start: patch.start ?? cur.start, end: patch.end ?? cur.end } : null } };
    });
  const num = (k: keyof Availability) => (e: React.ChangeEvent<HTMLInputElement>) => setAv((a) => ({ ...a, [k]: Math.max(0, Number(e.target.value) || 0) }));
  const save = () =>
    run("Re-planning…", async () => {
      await setSetting(db, "availability", JSON.stringify(av));
      const c = await reloadCfg();
      toast(describeChange(await afterChange(db, c)));
    });
  return (
    <section className="card">
      <h2>4 · When can you study?</h2>
      <p className="hint">Study blocks only go inside these hours, never on top of your classes.</p>
      <table className="hours">
        <tbody>
          {[1, 2, 3, 4, 5, 6, 0].map((d) => {
            const w = av.windows[d];
            return (
              <tr key={d}>
                <td><label className="inline"><input type="checkbox" checked={Boolean(w)} onChange={(e) => setDay(d, { on: e.target.checked })} /> {WEEKDAYS[d]}</label></td>
                <td><input type="time" disabled={!w} value={w?.start ?? ""} onChange={(e) => setDay(d, { start: e.target.value })} /></td>
                <td>to</td>
                <td><input type="time" disabled={!w} value={w?.end ?? ""} onChange={(e) => setDay(d, { end: e.target.value })} /></td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <div className="grid2">
        <label>Max block (min)<input type="number" value={av.maxBlockMinutes} onChange={num("maxBlockMinutes")} /></label>
        <label>Min block (min)<input type="number" value={av.minBlockMinutes} onChange={num("minBlockMinutes")} /></label>
        <label>Break between blocks (min)<input type="number" value={av.breakMinutes} onChange={num("breakMinutes")} /></label>
        <label>Finish before deadline (hours)<input type="number" value={av.bufferHours} onChange={num("bufferHours")} /></label>
      </div>
      <div className="row"><button className="primary" onClick={save}>Save & re-plan</button></div>
    </section>
  );
}
