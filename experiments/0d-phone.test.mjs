import assert from 'node:assert/strict';
import { once } from 'node:events';
import { test } from 'node:test';
import { createNotifier } from './0d-notify.mjs';
import { createPhoneServer } from './0d-phone-server.mjs';

const topics = { messages: 'secret-messages', replies: 'secret-replies' };

/** A pretend ntfy.sh, so tests send nothing to the internet. */
function fakeNtfy({ last = null, reply = () => new Response('{}') } = {}) {
  const calls = [];
  const saved = [];
  const fetch = async (url, options = {}) => { calls.push({ url, method: options.method, body: typeof options.body === 'string' ? JSON.parse(options.body) : null }); return reply(); };
  return { calls, saved, notifier: createNotifier({ topics, last, saveLast: (one) => saved.push(one), fetch }) };
}

test('a later message carries its delay and an id that is remembered', async () => {
  const { calls, saved, notifier } = fakeNtfy();
  assert.equal(await notifier.later(60), 1);
  assert.deepEqual([calls[0].url, calls[0].body.topic, calls[0].body.message, calls[0].body.delay], ['https://ntfy.sh/', topics.messages, 'Test 1', '60m']);
  assert.equal(calls[0].body.sequence_id, saved[0].id);
});

test('cancel and replace use the id of the last message', async () => {
  const { calls, notifier } = fakeNtfy({ last: { number: 3, id: 'test-abc' } });
  await notifier.cancel();
  await notifier.replace();
  assert.deepEqual([calls[0].method, calls[0].url], ['DELETE', 'https://ntfy.sh/secret-messages/test-abc']);
  assert.equal(calls[1].body.sequence_id, 'test-abc');
});

test('impossible delays and addresses are refused before anything is sent', async () => {
  const { calls, notifier } = fakeNtfy();
  for (const minutes of [0, 1.5, NaN, 5000]) await assert.rejects(notifier.later(minutes), /whole minutes/);
  for (const address of [undefined, 'http://pc.test', 'pc']) await assert.rejects(notifier.buttons(address), /tailscale serve status/);
  await assert.rejects(notifier.cancel(), /Nothing was sent/);
  assert.equal(calls.length, 0);
});

test('one button goes to the PC and one through ntfy', async () => {
  const { calls, notifier } = fakeNtfy();
  await notifier.buttons('https://pc.example.ts.net/');
  assert.deepEqual(calls[0].body.actions.map((one) => one.url), ['https://pc.example.ts.net/tap', 'https://ntfy.sh/secret-replies']);
});

test('a refusal from ntfy is an error without the topic name', async () => {
  const { notifier } = fakeNtfy({ reply: () => new Response('', { status: 429 }) });
  await assert.rejects(notifier.later(1), (error) => /429/.test(error.message) && !/secret/.test(error.message));
});

test('replies come through, and keep-alive lines are skipped', async () => {
  const lines = '{"event":"open"}\n{"event":"message","id":"r1","time":1000}\n{"event":"keepalive"}\n';
  const { notifier } = fakeNtfy({ reply: () => new Response(lines) });
  const replies = [];
  for await (const one of notifier.replies(0)) replies.push(one.id);
  assert.deepEqual(replies, ['r1']);
});

test('the page shows the internet state, a tap is logged, and nothing else answers', async (t) => {
  let taps = 0;
  const server = createPhoneServer({ logTap: () => { taps++; }, hasInternet: async () => false });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => server.close());
  const base = `http://127.0.0.1:${server.address().port}`;
  assert.match(await (await fetch(base)).text(), /It works.*Internet: no/s);
  await (await fetch(`${base}/tap`, { method: 'POST' })).text();
  const getTap = await fetch(`${base}/tap`);
  assert.deepEqual([taps, getTap.status], [1, 404]);
});
