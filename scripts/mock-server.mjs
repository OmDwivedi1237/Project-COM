// Fake Canvas + fake OpenAI-compatible LLM + fake ntfy, for demos and end-to-end checks.
// All data is invented and dated relative to today.  Run: npm run mock  (port 8787)
//   Canvas URL:  http://localhost:8787        token: anything
//   AI base URL: http://localhost:8787/v1      model: mock
//   ntfy server: http://localhost:8787/ntfy    topic: anything      log: GET /_ntfy
import { createServer } from "node:http";

const PORT = Number(process.env.PORT || 8787);
const BASE = `http://localhost:${PORT}`;
const pad = (n) => String(n).padStart(2, "0");
const day = (offset, h = 23, m = 59) => {
  const d = new Date();
  d.setDate(d.getDate() + offset);
  d.setHours(h, m, 0, 0);
  return d;
};
const ymd = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
// Term started on the Monday 4 weeks ago.
const termStart = (() => { const d = day(-28, 0, 0); d.setDate(d.getDate() - ((d.getDay() + 6) % 7)); return d; })();
const termEnd = day(100, 0, 0);
const holiday = new Date(termStart); holiday.setDate(holiday.getDate() + 7); // Monday of week 2

const COURSES = [
  { id: 101, name: "General Chemistry I", course_code: "CHEM 101",
    syllabus_body: `<h2>CHEM 101 – General Chemistry I</h2><p>Lectures: Monday, Wednesday, Friday 10:00–10:50 AM, Science Hall 120.</p>
      <p>Term: ${ymd(termStart)} to ${ymd(termEnd)}. No class on ${ymd(holiday)} (holiday).</p>
      <p>Midterm 1: ${ymd(day(9))}. Quiz 3: ${ymd(day(5))}. Read chapter 4 before ${ymd(day(3))}.</p>
      <p>Grading: problem sets 30%, quizzes 10%, midterms 30%, final 30%. Lecture slides are posted in Files as "Lecture NN.pdf".</p>` },
  { id: 202, name: "World History Since 1500", course_code: "HIST 110",
    syllabus_body: `<p>HIST 110. We meet Tuesday and Thursday 1:00–2:15 PM. Term ${ymd(termStart)} – ${ymd(termEnd)}. Essay 1 due ${ymd(day(6))}.</p>` },
];

const ASSIGNMENTS = {
  101: [
    { id: 1001, name: "Problem Set 4", due_at: day(2).toISOString(), points_possible: 20, submission: { workflow_state: "unsubmitted" } },
    { id: 1002, name: "Problem Set 3", due_at: day(-5).toISOString(), points_possible: 20, submission: { workflow_state: "graded" } },
    { id: 1003, name: "Lab Report 2", due_at: day(6).toISOString(), points_possible: 50, submission: { workflow_state: "unsubmitted" } },
  ],
  202: [
    { id: 2001, name: "Reading Response 5", due_at: day(1).toISOString(), points_possible: 10, submission: { workflow_state: "unsubmitted" } },
    { id: 2002, name: "Essay 1: Columbian Exchange", due_at: day(6).toISOString(), points_possible: 100, submission: { workflow_state: "unsubmitted" } },
  ],
};
for (const [cid, list] of Object.entries(ASSIGNMENTS))
  for (const a of list) Object.assign(a, { description: `<p>${a.name} instructions.</p>`, html_url: `${BASE}/courses/${cid}/assignments/${a.id}` });

const FILES = {
  101: Array.from({ length: 14 }, (_, i) => ({ id: 5000 + i, display_name: `Lecture ${pad(i + 1)}.pdf`, url: `${BASE}/files/${5000 + i}/download` })),
  202: [{ id: 6000, display_name: "HIST110 Syllabus.docx", url: `${BASE}/files/6000/download` }],
};
const MODULES = {
  101: [{ id: 1, name: "Week 3", items: [{ id: 900, title: "L07 worked examples", type: "Page", html_url: `${BASE}/courses/101/pages/l07` }] }],
  202: [{ id: 2, name: "Week 1", items: [{ id: 901, title: "Lecture 1 – Intro slides", type: "File", html_url: `${BASE}/courses/202/files/6001` }] }],
};

const ntfyLog = [];

function send(res, status, body, headers = {}) {
  res.writeHead(status, { "Content-Type": "application/json", "Access-Control-Allow-Origin": "*", "Access-Control-Allow-Headers": "*", "Access-Control-Allow-Methods": "*", "Access-Control-Expose-Headers": "Link", ...headers });
  res.end(typeof body === "string" ? body : JSON.stringify(body));
}
const readBody = (req) => new Promise((r) => { let s = ""; req.on("data", (c) => (s += c)); req.on("end", () => r(s)); });

function llmReply(messages) {
  const user = messages.filter((m) => m.role === "user").pop()?.content ?? "";
  const system = messages.find((m) => m.role === "system")?.content ?? "";
  if (user.includes("SYLLABUS:")) {
    const chem = user.includes("CHEM");
    return JSON.stringify(chem
      ? { meeting: { days: ["Mon", "Wed", "Fri"], start_time: "10:00 AM", end_time: "10:50 AM" }, term_start: ymd(termStart), term_end: ymd(termEnd), no_class_dates: [ymd(holiday)],
          items: [{ date: ymd(day(9)), type: "exam", title: "Midterm 1" }, { date: ymd(day(5)), type: "quiz", title: "Quiz 3" }, { date: ymd(day(3)), type: "reading", title: "Chapter 4" }] }
      : { meeting: { days: ["TTh"], start_time: "1:00 PM", end_time: "2:15 PM" }, term_start: ymd(termStart), term_end: ymd(termEnd), no_class_dates: [],
          items: [{ date: ymd(day(6)), type: "assignment", title: "Essay 1" }] });
  }
  if (user.includes("Estimate total focused work minutes")) {
    const list = JSON.parse(user.slice(user.lastIndexOf("\n\n[") + 2));
    return JSON.stringify({ estimates: list.map((t) => ({ id: t.id, minutes: t.kind === "exam" ? 240 : t.points >= 50 ? 150 : 60 })) });
  }
  if (user === "Reply with just the word OK.") return "OK";
  const today = system.match(/Today: (\d{4}-\d{2}-\d{2})/)?.[1];
  if (/skip|miss/i.test(user)) {
    const code = /hist/i.test(user) ? "HIST 110" : "CHEM 101";
    const id = system.match(new RegExp(`^(\\d+) \\| ${code}`, "m"))?.[1];
    const dates = [...system.matchAll(new RegExp(`${code} lecture \\d+ on (\\d{4}-\\d{2}-\\d{2})`, "g"))].map((m) => m[1]).filter((d) => d < today);
    const date = dates.sort().pop() ?? today;
    return JSON.stringify({ reply: `No problem — I'll set up a catch-up for ${code}.`, action: { type: "mark_missed", course_id: Number(id), date } });
  }
  if (/due/i.test(user)) return JSON.stringify({ reply: "Here's what's coming up:", action: { type: "list_due", days: 7 } });
  if (/re-?plan/i.test(user)) return JSON.stringify({ reply: "Rebuilding your plan.", action: { type: "replan" } });
  return JSON.stringify({ reply: "Start with whatever is due soonest — check the Plan tab for tonight's blocks.", action: null });
}

createServer((req, res) => handle(req, res).catch((e) => { console.error(e); send(res, 500, { error: String(e) }); }))
  .listen(PORT, () => console.log(`Mock Canvas/LLM/ntfy on ${BASE}  (ntfy log: ${BASE}/_ntfy)`));

async function handle(req, res) {
  const url = new URL(req.url, BASE);
  const p = url.pathname;
  if (req.method === "OPTIONS") return send(res, 204, "");
  if (p === "/_ntfy") return send(res, 200, ntfyLog);

  if (p.startsWith("/ntfy")) {
    if (req.method === "POST") {
      const msg = JSON.parse(await readBody(req));
      ntfyLog.push({ action: "publish", ...msg, received_at: new Date().toISOString() });
      return send(res, 200, { id: Math.random().toString(36).slice(2), ...msg });
    }
    const [, , topic, seq] = p.split("/");
    ntfyLog.push({ action: "cancel", topic, sequence_id: seq, received_at: new Date().toISOString() });
    return send(res, 200, {});
  }

  if (p === "/v1/chat/completions") {
    const body = JSON.parse(await readBody(req));
    return send(res, 200, { choices: [{ message: { role: "assistant", content: llmReply(body.messages) } }] });
  }

  if (p.startsWith("/api/v1/")) {
    if (!req.headers.authorization?.startsWith("Bearer ")) return send(res, 401, { errors: [{ message: "Invalid access token." }] });
    const parts = p.slice(8).split("/");
    if (p === "/api/v1/users/self") return send(res, 200, { id: 1, name: "Demo Student" });
    if (p === "/api/v1/courses") return send(res, 200, COURSES);
    const cid = Number(parts[1]);
    if (parts[2] === "assignments") {
      // Two pages, to exercise Link-header pagination.
      const all = ASSIGNMENTS[cid] ?? [];
      const page = Number(url.searchParams.get("page") || 1);
      const headers = page === 1 && all.length > 1 ? { Link: `<${BASE}/api/v1/courses/${cid}/assignments?page=2&per_page=100>; rel="next"` } : {};
      return send(res, 200, page === 1 ? all.slice(0, 1) : all.slice(1), headers);
    }
    if (parts[2] === "files") return cid === 202 ? send(res, 403, { status: "unauthorized" }) : send(res, 200, FILES[cid] ?? []);
    if (parts[2] === "modules") return send(res, 200, MODULES[cid] ?? []);
    return send(res, 404, { errors: [{ message: "not found" }] });
  }
  res.writeHead(200, { "Content-Type": "text/html" });
  res.end(`<h1>Mock page</h1><p>${p}</p>`);
}
