// Test 0C: checks the answer lists, and scores a model's two runs against them.
// Usage: node experiments/0c-score.mjs check | score <model>
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain, privateDir, runMain, writeJson } from './lib.mjs';

export const KINDS = ['syllabus', 'assignment_description', 'announcement', 'slide_deck'];
export const ITEM_TYPES = ['exam', 'quiz', 'assignment', 'project', 'discussion', 'participation', 'other'];
export const DATE_KINDS = ['stated', 'worked_out', 'tentative', 'none'];
export const POLICY_TYPES = ['late_work', 'absence', 'exam_rules', 'grading', 'other'];
export const RUNS = [1, 2];

export const modelFolder = (model) => model.replace(/[^\w.-]/g, '_');
export const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));

export const normalize = (text) => (text ?? '').toLowerCase()
  .replace(/[\u2018\u2019]/g, "'").replace(/[\u201c\u201d]/g, '"').replace(/[\u2010-\u2015\u2212]/g, '-')
  .replace(/\s+/g, ' ').trim();

export function isRealQuote(quote, source) {
  const wanted = normalize(quote);
  return wanted !== '' && normalize(source).includes(wanted);
}

function isRealDate(text) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(text)) return false;
  const day = new Date(`${text}T00:00:00Z`);
  return !Number.isNaN(day.getTime()) && day.toISOString().startsWith(text);
}

/** Every problem in one answer list, in words. An empty list means it is valid. */
export function checkAnswer(answer, source) {
  const problems = [];
  const need = (isGood, text) => { if (!isGood) problems.push(text); };
  const needDate = (value, name) => need(value === null || isRealDate(value), `${name}: "${value}" is not a real date (YYYY-MM-DD) or null`);
  need(answer.format_version === 1, 'format_version must be 1');
  need(KINDS.includes(answer.kind), `kind must be one of ${KINDS.join(', ')}`);
  need(answer.checked_by_user === true, 'checked_by_user is not true yet');
  for (const list of ['items', 'policies', 'date_changes', 'missing']) need(Array.isArray(answer[list]), `${list} must be a list`);
  if (problems.some((one) => one.endsWith('must be a list'))) return problems;
  needDate(answer.term?.starts_on ?? null, 'term.starts_on');
  needDate(answer.term?.ends_on ?? null, 'term.ends_on');
  needDate(answer.posted_on ?? null, 'posted_on');

  const ids = new Set();
  answer.items.forEach((item, index) => {
    const name = `items[${index}]`;
    need(item.id && !ids.has(item.id), `${name}: id is empty or used twice`);
    ids.add(item.id);
    need(item.title, `${name}: title is empty`);
    need(ITEM_TYPES.includes(item.type), `${name}: type must be one of ${ITEM_TYPES.join(', ')}`);
    need(DATE_KINDS.includes(item.date_kind), `${name}: date_kind must be one of ${DATE_KINDS.join(', ')}`);
    needDate(item.date, `${name}.date`);
    need(item.weight_percent === null || typeof item.weight_percent === 'number', `${name}: weight_percent must be a number or null`);
  });
  answer.policies.forEach((policy, index) => need(POLICY_TYPES.includes(policy.type), `policies[${index}]: type must be one of ${POLICY_TYPES.join(', ')}`));
  answer.date_changes.forEach((change, index) => {
    need(change.title, `date_changes[${index}]: title is empty`);
    needDate(change.old_date, `date_changes[${index}].old_date`);
    needDate(change.new_date, `date_changes[${index}].new_date`);
  });
  for (const list of ['items', 'policies', 'date_changes']) {
    answer[list].forEach((one, index) => need(isRealQuote(one.quote, source), `${list}[${index}]: the quote is not in source.txt`));
  }
  return problems;
}

const wordsOf = (title) => new Set(normalize(title).match(/[\p{L}\p{N}]+/gu) ?? []);
const numbersOf = (words) => [...words].filter((word) => /^\d+$/.test(word)).sort().join();

/** 0 to 1: the share of words two titles have in common. "Midterm 1" and "Midterm 2" have none. */
function titleMatch(first, second) {
  const [a, b] = [wordsOf(first), wordsOf(second)];
  if (!a.size || !b.size) return 0;
  if (numbersOf(a) && numbersOf(b) && numbersOf(a) !== numbersOf(b)) return 0;
  return [...a].filter((word) => b.has(word)).length / Math.max(a.size, b.size);
}

/** Pairs each expected entry with at most one of the model's, best pair first. */
function pairUp(expected, found, isSameOtherwise, dateField) {
  const candidates = expected.flatMap((want, i) => found.map((got, j) => {
    const title = titleMatch(want.title, got.title);
    const isSame = title >= 0.5 || isSameOtherwise(want, got);
    return { i, j, isSame, rank: title * 2 + (want[dateField] === got[dateField] ? 1 : 0) };
  })).filter((one) => one.isSame).sort((a, b) => b.rank - a.rank);
  const partners = new Map();
  const used = new Set();
  for (const { i, j } of candidates) {
    if (partners.has(i) || used.has(j)) continue;
    partners.set(i, j);
    used.add(j);
  }
  return { partners, invented: found.filter((_, j) => !used.has(j)) };
}

function gradeList(expected, found, dateField, isSameOtherwise) {
  const { partners, invented } = pairUp(expected, found, isSameOtherwise, dateField);
  const rows = expected.map((want, i) => {
    const got = found[partners.get(i)];
    if (!got) return { result: 'missed', want };
    const result = got[dateField] === want[dateField] ? 'found' : got.uncertain ? 'flagged_uncertain' : 'wrong_date';
    return { result, want, got, hasWrongType: want.type !== got.type };
  });
  return { rows, invented };
}

/** Scores one run on one document. */
export function scoreDocument(answer, model, source) {
  const items = gradeList(answer.items, model.items ?? [], 'date', (want, got) => want.date !== null && want.type === got.type && want.date === got.date);
  const changes = gradeList(answer.date_changes, model.date_changes ?? [], 'new_date', (want, got) => want.new_date !== null && want.new_date === got.new_date);
  const rows = [...items.rows, ...changes.rows];
  const invented = [...items.invented, ...changes.invented];
  const count = (result) => rows.filter((row) => row.result === result).length;
  const dated = [...(model.items ?? []).filter((one) => one.date), ...(model.date_changes ?? []).filter((one) => one.new_date)];
  const fakeQuotes = dated.filter((one) => !isRealQuote(one.quote, source));
  const policyTypes = new Set((model.policies ?? []).map((one) => one.type));
  const score = {
    expected: rows.length, found: count('found'), flagged: count('flagged_uncertain'), wrongDate: count('wrong_date'), missed: count('missed'),
    invented: invented.length, dates: dated.length, fakeQuotes: fakeQuotes.length,
    saidUncertain: [...(model.items ?? []), ...(model.date_changes ?? [])].filter((one) => one.uncertain).length,
    wrongType: items.rows.filter((row) => row.hasWrongType).length,
    policies: `${answer.policies.filter((one) => policyTypes.has(one.type)).length}/${answer.policies.length}`,
  };
  return { ...score, isPass: score.missed === 0 && score.wrongDate === 0 && score.fakeQuotes === 0, rows, inventedEntries: invented, fakeQuoteEntries: fakeQuotes };
}

export function listDocuments(dir) {
  const root = join(dir, 'scoring-set');
  if (!existsSync(root)) throw new Error('There is no scoring-set folder yet (Task 4).');
  return readdirSync(root, { withFileTypes: true }).filter((entry) => entry.isDirectory()).map(({ name }) => ({ id: name, folder: join(root, name) }));
}

function check(dir) {
  let bad = 0;
  for (const { id, folder } of listDocuments(dir)) {
    let problems;
    try {
      const answer = readJson(join(folder, 'answer.json'));
      problems = answer.kind === 'slide_deck' ? [] : checkAnswer(answer, readFileSync(join(folder, 'source.txt'), 'utf8'));
    } catch (error) {
      problems = [`could not be read: ${error.code ?? 'answer.json is not valid JSON'}`];
    }
    if (problems.length) bad++;
    console.log(`${id}: ${problems.length ? `\n  ${problems.join('\n  ')}` : 'valid'}`);
  }
  if (bad) throw new Error(`${bad} answer lists need fixing.`);
}

function score(dir, model) {
  if (!model) throw new Error('Name the model, for example: score qwen3.5:9b');
  const details = [];
  console.log('| Document | Run | Expected | Found | Flagged | Wrong date | Missed | Invented | Dates | Fake quotes | Said uncertain | Policies | Pass |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|');
  for (const { id, folder } of listDocuments(dir)) {
    const answer = readJson(join(folder, 'answer.json'));
    if (answer.kind === 'slide_deck' || !answer.checked_by_user) continue;
    for (const run of RUNS) {
      const path = join(dir, 'model-runs', modelFolder(model), id, `run-${run}.json`);
      if (!existsSync(path)) throw new Error(`${id} has no run ${run} for this model. Run 0c-run-models.mjs run first.`);
      const result = scoreDocument(answer, readJson(path).answer, readFileSync(join(folder, 'source.txt'), 'utf8'));
      details.push({ id, run, ...result });
      console.log(`| ${[id, run, result.expected, result.found, result.flagged, result.wrongDate, result.missed, result.invented, result.dates, result.fakeQuotes, result.saidUncertain, result.policies, result.isPass ? 'yes' : 'NO'].join(' | ')} |`);
    }
  }
  if (!details.length) throw new Error('No checked answer lists to score against.');
  const path = join(dir, 'model-runs', modelFolder(model), 'details.json');
  writeJson(path, details);
  console.log(`\n${model}: ${details.every((one) => one.isPass) ? 'PASS' : 'FAIL'} (both runs of every document must pass)\nRead every missed and invented row, private: ${path}`);
}

if (isMain(import.meta.url)) {
  runMain(([command, model]) => {
    if (command === 'check') return check(privateDir());
    if (command === 'score') return score(privateDir(), model);
    throw new Error('Use: check | score <model>');
  });
}
