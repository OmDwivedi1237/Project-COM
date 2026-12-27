import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createClient, TokenRefused } from './0a-canvas-client.mjs';
import { aliasFor, drawTable, filesWithToken, linkKind, readHtmlLinks, runProbe } from './0a-canvas-probe.mjs';
import { privateDir } from './lib.mjs';

const origin = 'https://canvas.test';
const token = 'made-up-token-1234567890';
const answer = (body, { status = 200, headers = {} } = {}) => new Response(typeof body === 'string' ? body : JSON.stringify(body), { status, headers });

/** A pretend Canvas. `routes` maps a path to an answer, or to a function called with the attempt number. */
function fakeCanvas(routes) {
  const calls = [];
  const fetch = async (url, options) => {
    const { href, pathname } = new URL(url);
    calls.push({ href, method: options.method, token: options.headers.Authorization });
    const path = pathname.replace('/api/v1/', '');
    const route = routes[href] ?? routes[path];
    if (route === undefined) return answer({}, { status: 404 });
    const result = typeof route === 'function' ? route(calls.filter((call) => call.href === href).length) : route;
    if (result instanceof Error) throw result;
    return result instanceof Response ? result.clone() : answer(result);
  };
  const waits = [];
  return { calls, waits, client: createClient({ origin, token, fetch, sleep: async (ms) => { waits.push(ms); } }) };
}

const course = {
  id: 7, name: 'Secret Name 101', time_zone: 'America/New_York', access_restricted_by_date: false,
  syllabus_body: '<p><a href="/courses/7/files/55/download">Syllabus</a></p>',
  term: { start_at: '2026-08-24T00:00:00Z', end_at: '2026-12-18T00:00:00Z' },
  enrollments: [{ computed_current_score: 91.5 }],
};
const goodRoutes = () => ({
  'users/self': { id: 1, name: 'Secret Person' },
  courses: (attempt) => answer(attempt ? [course] : []),
  'courses/7/assignments': [
    { name: 'Secret Essay', due_at: '2026-10-01T03:59:00Z', description: '<a href="https://www.webassign.net/x">hw</a>', submission: { workflow_state: 'graded' } },
    { name: 'Undated', due_at: null, description: null, submission: null },
  ],
  'courses/7/quizzes': [],
  'courses/7/modules': [{ id: 3, items: null }],
  'courses/7/modules/3/items': [{ type: 'File', content_id: 56 }, { type: 'ExternalUrl', external_url: 'https://school.hosted.panopto.com/v' }],
  'courses/7/files': answer({}, { status: 403 }),
  'courses/7/files/55': { id: 55, size: 10, url: `${origin}/files/55/download?verifier=x` },
  'courses/7/files/56': { id: 56, size: 10, url: `${origin}/files/56/download?verifier=x` },
  'https://canvas.test/files/56/download?verifier=x': answer('', { status: 302, headers: { location: 'https://files.test/abc' } }),
  'https://canvas.test/files/55/download?verifier=x': answer('', { status: 302, headers: { location: 'https://files.test/abc' } }),
  'https://files.test/abc': answer('0123456789'),
  'courses/7/pages': answer({}, { status: 404 }),
  'courses/7/front_page': answer({}, { status: 404 }),
  announcements: [{ message: 'No links' }],
  calendar_events: [],
  'courses/7/assignment_groups': [{ group_weight: 40 }, { group_weight: 0 }],
});

test('the probe reads a course, and separates readable, empty and blocked', async () => {
  const { client } = fakeCanvas(goodRoutes());
  const { results, hasErrors, facts } = await runProbe({ client, origin });
  const { cells } = results[0];
  assert.equal(cells['Assignments: all / with due dates / with descriptions'], 'R 2/1/1');
  assert.equal(cells['Own submission status'], 'R 1');
  assert.equal(cells.Quizzes, 'E');
  assert.equal(cells['Modules / items'], 'R 1/2');
  assert.equal(cells['File list'], 'B (403)');
  assert.equal(cells['Files through links'], 'R 2 of 2 tried');
  assert.equal(cells['Downloading one file'], 'R');
  assert.equal(cells['Pages / front page'], 'B (404) / B (404)');
  assert.equal(cells['Grade groups / with weights'], 'R 2/1');
  assert.equal(cells['Links: recordings / homework sites / other'], '1/1/0');
  assert.equal(hasErrors, false);
  assert.ok(facts.includes('Downloads go to another host: yes'));
});

test('only GET is used, and only Canvas gets the token', async () => {
  const { client, calls } = fakeCanvas(goodRoutes());
  await runProbe({ client, origin });
  assert.ok(calls.every((call) => call.method === 'GET'));
  assert.ok(calls.filter((call) => call.href.startsWith(origin)).every((call) => call.token === `Bearer ${token}`));
  const elsewhere = calls.filter((call) => !call.href.startsWith(origin));
  assert.equal(elsewhere.length, 1);
  assert.equal(elsewhere[0].token, undefined);
  assert.ok(calls.every((call) => !call.href.includes(token)));
});

test('the table and the progress lines hold no names and no scores', async () => {
  const { client } = fakeCanvas(goodRoutes());
  const said = [];
  const { results, facts } = await runProbe({ client, origin, say: (line) => said.push(line) });
  const shown = [drawTable(results), ...facts, ...said].join('\n');
  assert.doesNotMatch(shown, /Secret|91\.5|files\/55|panopto|webassign|canvas\.test/);
});

test('a list is read to its last page', async () => {
  const { client } = fakeCanvas({
    'https://canvas.test/api/v1/things': answer([1, 2], { headers: { link: `<${origin}/api/v1/things?page=2>; rel="next", <${origin}/x>; rel="last"` } }),
    'https://canvas.test/api/v1/things?page=2': [3],
  });
  assert.deepEqual((await client.list('things')).body, [1, 2, 3]);
});

test('a next page on another site is refused, and gets no token', async () => {
  const { client, calls } = fakeCanvas({ things: answer([1], { headers: { link: '<https://evil.test/api/v1/things>; rel="next"' } }) });
  await assert.rejects(client.list('things'), /outside your Canvas/);
  assert.equal(calls.length, 1);
});

test('a list that breaks off halfway is an error, not a short list', async () => {
  const { client } = fakeCanvas({
    'https://canvas.test/api/v1/things': answer([1], { headers: { link: `<${origin}/api/v1/things?page=2>; rel="next"` } }),
    'https://canvas.test/api/v1/things?page=2': answer({}, { status: 403 }),
  });
  assert.equal((await client.judge(await client.list('things'))).state, 'error');
});

test('a busy Canvas is asked again after the time it names', async () => {
  const { client, waits } = fakeCanvas({ things: (attempt) => (attempt < 3 ? answer('', { status: 429, headers: { 'retry-after': '7' } }) : answer([1])) });
  assert.equal((await client.list('things')).ok, true);
  assert.deepEqual(waits, [7000, 7000]);
});

test('a lost connection is retried twice, then reported as an error', async () => {
  const { client, calls } = fakeCanvas({ things: () => new Error('offline') });
  assert.deepEqual(await client.judge(await client.list('things')), { state: 'error', code: 'no connection' });
  assert.equal(calls.length, 3);
});

test('a login page instead of data is an error, not an empty course', async () => {
  const { client } = fakeCanvas({ things: answer('<html>Sign in</html>') });
  assert.equal((await client.judge(await client.list('things'))).state, 'error');
});

test('a 401 is "blocked" while the token works, and stops everything when it died', async () => {
  const alive = fakeCanvas({ 'users/self': { id: 1 }, things: answer({}, { status: 401 }) }).client;
  assert.deepEqual(await alive.judge(await alive.list('things')), { state: 'blocked', code: 401 });
  const dead = fakeCanvas({ 'users/self': answer({}, { status: 401 }), things: answer({}, { status: 401 }) }).client;
  await assert.rejects(async () => dead.judge(await dead.list('things')), TokenRefused);
});

test('a refused token stops the probe before any course is called blocked', async () => {
  const { client, calls } = fakeCanvas({ 'users/self': answer({}, { status: 401 }) });
  await assert.rejects(runProbe({ client, origin }), /did not accept the token/);
  assert.equal(calls.length, 1);
});

test('a closed course is called closed and is not read', async () => {
  const { client, calls } = fakeCanvas({ 'users/self': { id: 1 }, courses: [{ id: 9, access_restricted_by_date: true }] });
  const { results } = await runProbe({ client, origin });
  assert.equal(results[0].cells, undefined);
  assert.ok(!calls.some((call) => call.href.includes('/courses/9')));
});

test('aliases stay the same when the probe runs again', async () => {
  const { client } = fakeCanvas(goodRoutes());
  const { aliases } = await runProbe({ client, origin, knownAliases: { 1: { alias: 'Course A' }, 7: { alias: 'Course B' } } });
  assert.equal(aliases[7].alias, 'Course B');
  assert.equal(aliasFor(25), 'Course Z');
  assert.equal(aliasFor(26), 'Course AA');
});

test('links in course text are sorted into files and outside sites', () => {
  const found = readHtmlLinks('<a href="/files/8?wrap=1">a</a><img src="https://x.test/i.png"><a href="mailto:a@b.c">m</a><a href="#top">t</a>', origin);
  assert.deepEqual(found, { fileIds: ['8'], outside: ['https://x.test/i.png'] });
  assert.deepEqual(['https://youtu.be/1', 'https://www.gradescope.com', 'https://x.test'].map(linkKind), ['recording', 'homework', 'other']);
});

test('a token in a saved file is found', () => {
  const dir = mkdtempSync(join(tmpdir(), 'probe-'));
  writeFileSync(join(dir, 'a.json'), `{"x":"${token}"}`);
  writeFileSync(join(dir, 'b.json'), '{}');
  assert.deepEqual(filesWithToken(dir, token), ['a.json']);
  rmSync(dir, { recursive: true });
});

test('a private folder inside the public repo is refused', () => {
  const repo = join(dirname(fileURLToPath(import.meta.url)), '..');
  for (const inside of [repo, join(repo, 'data'), join(repo, '..data')]) assert.throws(() => privateDir({ CANVAS_PRIVATE_DIR: inside }), /inside the repo/);
});
