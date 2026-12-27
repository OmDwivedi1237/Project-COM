// Test 0D: sends test messages to your phone through ntfy.sh. They only say "Test 1" and so on.
// Usage: node experiments/0d-notify.mjs setup | later <minutes> | cancel | replace | buttons <page address> | listen | pending
import { randomBytes } from 'node:crypto';
import { appendFileSync, existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain, privateDir, runMain, writeJson } from './lib.mjs';

const NTFY = 'https://ntfy.sh';
const REPLACE_MINUTES = 15;
const MAX_MINUTES = 3 * 24 * 60; // ntfy's longest delay
const RECONNECT_MS = 5000;

const newTopic = () => randomBytes(16).toString('hex');

export function createNotifier({ topics, last, saveLast, fetch = globalThis.fetch }) {
  async function ask(path, options) {
    let response;
    try { response = await fetch(`${NTFY}${path}`, options); } catch { throw new Error('ntfy.sh could not be reached.'); }
    if (!response.ok) throw new Error(`ntfy.sh refused the request (${response.status}).`);
    return response;
  }
  const publish = (message) => ask('/', { method: 'POST', body: JSON.stringify({ topic: topics.messages, title: 'Phone test', ...message }) });
  const needLast = () => { if (!last?.id) throw new Error('Nothing was sent yet. Run "later" first.'); };

  return {
    async later(minutes) {
      if (!Number.isInteger(minutes) || minutes < 1 || minutes > MAX_MINUTES) throw new Error(`Give whole minutes from 1 to ${MAX_MINUTES}, for example: later 60`);
      const next = { number: (last?.number ?? 0) + 1, id: `test-${randomBytes(6).toString('hex')}` };
      await publish({ message: `Test ${next.number}`, delay: `${minutes}m`, sequence_id: next.id });
      saveLast(next);
      return next.number;
    },
    async cancel() {
      needLast();
      await ask(`/${topics.messages}/${last.id}`, { method: 'DELETE' });
      return last.number;
    },
    async replace() {
      needLast();
      await publish({ message: `Test ${last.number}, new version`, delay: `${REPLACE_MINUTES}m`, sequence_id: last.id });
      return last.number;
    },
    async buttons(pageAddress) {
      let page;
      try { page = new URL(pageAddress); } catch { /* reported below */ }
      if (page?.protocol !== 'https:') throw new Error('Give the address from "tailscale serve status", for example: buttons https://my-pc.example.ts.net');
      await publish({
        message: 'Test buttons',
        actions: [
          { action: 'http', label: 'A: to the PC', url: `${page.origin}/tap`, method: 'POST', clear: true },
          { action: 'http', label: 'B: through ntfy', url: `${NTFY}/${topics.replies}`, method: 'POST', body: 'tap B', clear: true },
        ],
      });
    },
    async pending() {
      const text = await (await ask(`/${topics.messages}/json?poll=1&scheduled=1`)).text();
      const now = Date.now() / 1000;
      return text.split('\n').filter(Boolean).map((line) => JSON.parse(line)).filter((one) => one.event === 'message' && one.time > now);
    },
    /** Yields a tap for each reply. `since` picks up what was sent while the PC was asleep. */
    async* replies(since) {
      const response = await ask(`/${topics.replies}/json?since=${since}`);
      const decoder = new TextDecoder();
      let rest = '';
      for await (const chunk of response.body) {
        const lines = (rest + decoder.decode(chunk, { stream: true })).split('\n');
        rest = lines.pop();
        for (const line of lines.filter(Boolean)) {
          const reply = JSON.parse(line);
          if (reply.event === 'message') yield { id: reply.id, sentAt: new Date(reply.time * 1000) };
        }
      }
    },
  };
}

async function listen(notifier, logPath) {
  let since = Math.floor(Date.now() / 1000);
  console.log('Listening for button B. Press Ctrl+C to stop.');
  for (;;) {
    try {
      for await (const { id, sentAt } of notifier.replies(since)) {
        since = id;
        const line = `${new Date().toISOString()} tap B arrived, ${((Date.now() - sentAt) / 1000).toFixed(0)} s after it was sent`;
        appendFileSync(logPath, `${line}\n`);
        console.log(line);
      }
    } catch (error) {
      console.log(`Lost the connection (${error.message}). Trying again.`);
    }
    await new Promise((done) => setTimeout(done, RECONNECT_MS));
  }
}

async function main([command, value]) {
  const folder = join(privateDir(), 'phone');
  const topicsPath = join(folder, 'topics.json');
  const lastPath = join(folder, 'last.json');
  if (command === 'setup') {
    if (existsSync(topicsPath)) throw new Error(`Already set up. The topic names are in ${topicsPath}`);
    writeJson(topicsPath, { messages: newTopic(), replies: newTopic() });
    console.log(`Saved two secret topic names in ${topicsPath}\nSubscribe the phone to "messages". Never share these names.`);
    return;
  }
  if (!existsSync(topicsPath)) throw new Error('Run "setup" first.');
  const read = (path) => (existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : null);
  const notifier = createNotifier({ topics: read(topicsPath), last: read(lastPath), saveLast: (last) => writeJson(lastPath, last) });
  if (command === 'later') console.log(`Test ${await notifier.later(Number(value))} is due at ${new Date(Date.now() + value * 60_000).toLocaleTimeString()}.`);
  else if (command === 'cancel') console.log(`Test ${await notifier.cancel()} is cancelled. It must not arrive.`);
  else if (command === 'replace') console.log(`Test ${await notifier.replace()} is replaced. Only the new version must arrive, in ${REPLACE_MINUTES} minutes.`);
  else if (command === 'buttons') { await notifier.buttons(value); console.log('Sent. Tap A, then B.'); }
  else if (command === 'pending') { for (const one of await notifier.pending()) console.log(`${one.message}: ${new Date(one.time * 1000).toLocaleString()}`); console.log('End of the list.'); }
  else if (command === 'listen') await listen(notifier, join(folder, 'log.txt'));
  else throw new Error('Use: setup | later <minutes> | cancel | replace | buttons <page address> | listen | pending');
}

if (isMain(import.meta.url)) runMain(main);
