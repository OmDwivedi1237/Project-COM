// Test 0A: what can your own token read in each of your courses? You run this through 0a-run-probe.ps1.
// The console shows only aliases and counts. Names, scores and raw answers go to the private folder.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { createClient } from './0a-canvas-client.mjs';
import { isMain, privateDir, runMain, writeJson, writeText } from './lib.mjs';

const MAX_FILES_TRIED = 5;
const MAX_DOWNLOAD_BYTES = 5 * 1024 * 1024;
const YEAR_MS = 365 * 24 * 60 * 60 * 1000;
const RECORDING_SITES = /panopto|echo360|kaltura|mediasite|yuja|zoom\.us\/rec|youtube\.com|youtu\.be|vimeo\.com/i;
const HOMEWORK_SITES = /webassign|mylab|pearson|mheducation|cengage|gradescope|aleks\.com|wileyplus|zybooks|macmillan|achieve|webwork|perusall/i;

export const aliasFor = (index) => `Course ${index >= 26 ? String.fromCharCode(64 + Math.floor(index / 26)) : ''}${String.fromCharCode(65 + (index % 26))}`;

export function linkKind(address) {
  if (RECORDING_SITES.test(address)) return 'recording';
  return HOMEWORK_SITES.test(address) ? 'homework' : 'other';
}

/** Finds file ids and outside links in the HTML professors write. */
export function readHtmlLinks(html, origin) {
  const fileIds = [];
  const outside = [];
  for (const [, raw] of (html ?? '').matchAll(/(?:href|src)\s*=\s*["']([^"']+)["']/gi)) {
    let url;
    try { url = new URL(raw.replaceAll('&amp;', '&'), origin); } catch { continue; }
    if (!/^https?:$/.test(url.protocol)) continue;
    const fileId = url.origin === origin && url.pathname.match(/\/files\/(\d+)/)?.[1];
    if (fileId) fileIds.push(fileId);
    else if (url.origin !== origin) outside.push(url.href);
  }
  return { fileIds, outside };
}

const cell = ({ state, count, code }, detail) => ({
  readable: `R ${detail ?? count}`, empty: 'E', blocked: `B (${code})`, error: `error (${code})`,
}[state]);

const isClosed = (course) => course.access_restricted_by_date === true || !course.name;

async function readModules(client, base) {
  const modules = await client.list(`${base}/modules?include[]=items&include[]=content_details&per_page=100`);
  if (!modules.ok) return modules;
  for (const module of modules.body) {
    if (Array.isArray(module.items)) continue;
    const items = await client.list(`${base}/modules/${module.id}/items?include[]=content_details&per_page=100`);
    if (!items.ok) return items;
    module.items = items.body;
  }
  return modules;
}

async function tryFiles(client, base, fileIds, listed) {
  const linked = { tried: 0, opened: 0, blocked: 0, error: null };
  const known = [...listed];
  for (const id of fileIds.slice(0, MAX_FILES_TRIED)) {
    const answer = await client.get(`${base}/files/${id}`);
    const { state, code } = await client.judge(answer);
    linked.tried++;
    if (state === 'readable') { linked.opened++; known.unshift(answer.body); }
    else if (state === 'blocked') linked.blocked++;
    else linked.error = code;
  }
  const small = known.find((file) => file.url && file.size > 0 && file.size <= MAX_DOWNLOAD_BYTES);
  return { linked, download: small ? await client.measureFile(small.url, MAX_DOWNLOAD_BYTES) : null };
}

export async function probeCourse(client, origin, course, now) {
  const base = `courses/${course.id}`;
  const context = `context_codes[]=course_${course.id}&per_page=100`;
  const starts = course.start_at ?? course.term?.start_at ?? new Date(now - YEAR_MS).toISOString();
  const ends = course.end_at ?? course.term?.end_at ?? new Date(now).toISOString();
  const requests = {
    assignments: () => client.list(`${base}/assignments?include[]=submission&per_page=100`),
    quizzes: () => client.list(`${base}/quizzes?per_page=100`),
    modules: () => readModules(client, base),
    files: () => client.list(`${base}/files?per_page=100`),
    pages: () => client.list(`${base}/pages?include[]=body&per_page=100`),
    frontPage: () => client.get(`${base}/front_page`),
    announcements: () => client.list(`announcements?${context}&start_date=${encodeURIComponent(starts)}&end_date=${encodeURIComponent(ends)}`),
    events: () => client.list(`calendar_events?all_events=true&type=event&${context}`),
    assignmentEvents: () => client.list(`calendar_events?all_events=true&type=assignment&${context}`),
    groups: () => client.list(`${base}/assignment_groups?per_page=100`),
  };
  const raw = { course };
  const judged = {};
  for (const [name, request] of Object.entries(requests)) {
    const answer = await request();
    judged[name] = await client.judge(answer);
    raw[name] = answer.ok ? answer.body : null;
  }

  const items = (raw.modules ?? []).flatMap((module) => module.items);
  const html = [course.syllabus_body, raw.frontPage?.body, ...(raw.pages ?? []).map((page) => page.body),
    ...(raw.assignments ?? []).map((one) => one.description), ...(raw.announcements ?? []).map((one) => one.message)];
  const links = html.map((text) => readHtmlLinks(text, origin));
  const outside = new Set([...links.flatMap((found) => found.outside), ...items.map((item) => item.external_url).filter(Boolean)]);
  const fileIds = [...new Set([...items.filter((item) => item.type === 'File').map((item) => String(item.content_id)), ...links.flatMap((found) => found.fileIds)])];
  const { linked, download } = await tryFiles(client, base, fileIds, raw.files ?? []);

  const kinds = [...outside].map(linkKind);
  const countKind = (kind) => kinds.filter((one) => one === kind).length;
  const work = raw.assignments ?? [];
  const submissions = work.filter((one) => one.submission?.workflow_state).length;
  const hasScore = (course.enrollments ?? []).some((one) => one.computed_current_score != null);
  const weighted = (raw.groups ?? []).filter((group) => group.group_weight > 0).length;

  const linkedCell = () => {
    if (linked.error) return `error (${linked.error})`;
    if (!linked.tried) return 'E';
    return linked.opened ? `R ${linked.opened} of ${linked.tried} tried` : `B (0 of ${linked.tried} tried)`;
  };
  const downloadCell = () => {
    if (!download) return 'E';
    return download.ok ? 'R' : `${[401, 403, 404].includes(download.status) ? 'B' : 'error'} (${download.status})`;
  };

  return {
    raw,
    facts: { leftCanvas: download?.leftCanvas ?? false, codes: Object.values(judged).filter((one) => one.state === 'blocked').map((one) => one.code) },
    cells: {
      'Course details / start and end dates': `R / ${(course.start_at ?? course.term?.start_at) && (course.end_at ?? course.term?.end_at) ? 'R' : 'E'}`,
      'Syllabus page': course.syllabus_body?.trim() ? 'R' : 'E',
      'Assignments: all / with due dates / with descriptions': cell(judged.assignments, `${work.length}/${work.filter((one) => one.due_at).length}/${work.filter((one) => one.description).length}`),
      'Own submission status': judged.assignments.state === 'readable' ? (submissions ? `R ${submissions}` : 'E') : cell(judged.assignments),
      Quizzes: cell(judged.quizzes),
      'Modules / items': cell(judged.modules, `${raw.modules?.length}/${items.length}`),
      'File list': cell(judged.files),
      'Files through links': linkedCell(),
      'Downloading one file': downloadCell(),
      'Pages / front page': `${cell(judged.pages)} / ${cell(judged.frontPage)}`,
      Announcements: cell(judged.announcements),
      'Calendar events / assignment dates': `${cell(judged.events)} / ${cell(judged.assignmentEvents)}`,
      'Grade groups / with weights': cell(judged.groups, `${raw.groups?.length}/${weighted}`),
      'Current score': hasScore ? 'R (present, value not shown)' : 'E',
      'Links: recordings / homework sites / other': `${countKind('recording')}/${countKind('homework')}/${countKind('other')}`,
    },
  };
}

/** The table that is safe to share: rows are data types, columns are aliases. */
export function drawTable(results) {
  const rows = Object.keys(results.find((one) => one.cells)?.cells ?? {});
  return [
    `| Data | ${results.map((one) => one.alias).join(' | ')} |`,
    `|---|${results.map(() => '---').join('|')}|`,
    ...rows.map((row) => `| ${row} | ${results.map((one) => one.cells?.[row] ?? 'closed').join(' | ')} |`),
    `| How the professor organizes it | ${results.map(() => ' ').join(' | ')} |`,
  ].join('\n');
}

/** A private page with real names, for comparing with Canvas by eye. */
function drawComparison(results) {
  return results.filter((one) => one.raw).map(({ alias, raw }) => {
    const due = (raw.assignments ?? []).filter((one) => one.due_at).slice(0, 3)
      .map((one) => `- ${one.name}: due ${new Date(one.due_at).toLocaleString()}, status ${one.submission?.workflow_state ?? 'unknown'}`);
    const score = raw.course.enrollments?.find((one) => one.computed_current_score != null)?.computed_current_score;
    return [`## ${alias} = ${raw.course.name}`, `Assignments: ${raw.assignments?.length ?? 'not readable'}`, ...due, `Current score: ${score ?? 'not shown'}`].join('\n');
  }).join('\n\n');
}

function giveAliases(courses, known) {
  const aliases = { ...known };
  for (const { id, name } of courses) aliases[id] ??= { alias: aliasFor(Object.keys(aliases).length), name: name ?? 'closed' };
  return aliases;
}

export async function runProbe({ client, origin, knownAliases = {}, now = Date.now(), say = () => {} }) {
  const me = await client.get('users/self');
  if (me.status === 401) throw new Error('Canvas did not accept the token. Make a new one with 0a-save-token.ps1.');
  if (!me.ok) throw new Error(`Canvas could not be reached or gave an unexpected answer (${me.status}). Check the address and your internet.`);

  const courses = new Map();
  for (const state of ['active', 'completed']) {
    const answer = await client.list(`courses?enrollment_state=${state}&include[]=term&include[]=syllabus_body&include[]=total_scores&include[]=concluded&per_page=100`);
    if (!answer.ok) throw new Error(`The list of ${state} courses could not be read (${answer.status}).`);
    for (const course of answer.body) if (!courses.has(course.id)) courses.set(course.id, course);
  }
  const aliases = giveAliases([...courses.values()], knownAliases);
  const results = [];
  for (const course of courses.values()) {
    const { alias } = aliases[course.id];
    say(`${alias}: ${isClosed(course) ? 'closed' : 'reading'}`);
    results.push(isClosed(course) ? { alias, course } : { alias, course, ...(await probeCourse(client, origin, course, now)) });
  }

  const open = results.filter((one) => one.cells);
  const facts = [
    `Fields of /users/self: ${Object.keys(me.body).sort().join(', ')}`,
    `Codes for blocked pages: ${[...new Set(open.flatMap((one) => one.facts.codes))].join(', ') || 'none blocked'}`,
    `Courses with time_zone: ${open.filter((one) => one.course.time_zone).length} of ${open.length}`,
    `Courses with the access_restricted_by_date field: ${results.filter((one) => 'access_restricted_by_date' in one.course).length} of ${results.length}`,
    `Limit headers seen: ${[...client.rateHeaders].sort().join(', ') || 'none'}`,
    `Downloads go to another host: ${open.some((one) => one.facts.leftCanvas) ? 'yes' : 'no'}`,
  ];
  return { aliases, results, facts, hasErrors: open.some((one) => Object.values(one.cells).some((text) => text.includes('error'))) };
}

/** Every file in a folder that contains the token. There must be none. */
export function filesWithToken(dir, token) {
  return readdirSync(dir, { recursive: true }).filter((name) => {
    const path = join(dir, name);
    return statSync(path).isFile() && readFileSync(path, 'utf8').includes(token);
  });
}

async function main() {
  const token = process.env.CANVAS_TOKEN?.trim();
  delete process.env.CANVAS_TOKEN;
  if (!token) throw new Error('No token. Run 0a-run-probe.ps1, not this file.');
  const dir = privateDir();
  const origin = new URL(readFileSync(join(dir, 'canvas-address.txt'), 'utf8').trim()).origin;
  if (!origin.startsWith('https://')) throw new Error('The saved Canvas address must start with https://');
  const probeDir = join(dir, 'probe');
  const aliasPath = join(probeDir, 'aliases.json');
  const knownAliases = existsSync(aliasPath) ? JSON.parse(readFileSync(aliasPath, 'utf8')) : {};

  const { aliases, results, facts, hasErrors } = await runProbe({ client: createClient({ origin, token }), origin, knownAliases, say: console.log });

  const table = drawTable(results);
  writeJson(aliasPath, aliases);
  for (const one of results) if (one.raw) writeJson(join(probeDir, 'raw', `${one.alias}.json`), one.raw);
  writeText(join(probeDir, 'table.md'), `${table}\n\n${facts.map((fact) => `- ${fact}`).join('\n')}\n`);
  writeText(join(probeDir, 'compare.md'), `${drawComparison(results)}\n`);

  console.log(`\nSafe to share. R = readable, E = empty, B = blocked.\n\n${table}\n\n${facts.join('\n')}`);
  console.log(`\nToken found in the saved files: ${filesWithToken(probeDir, token).length ? 'YES. Delete the probe folder and tell the assistant.' : 'no'}`);
  console.log(`Private, do not share: ${join(probeDir, 'compare.md')} (check it against Canvas)`);
  if (hasErrors) throw new Error('some cells say "error". Run this again.');
}

if (isMain(import.meta.url)) runMain(main);
