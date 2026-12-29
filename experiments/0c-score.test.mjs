import assert from 'node:assert/strict';
import { test } from 'node:test';
import { contextSizeFor, withPageNumbers } from './0c-run-models.mjs';
import { checkAnswer, isRealQuote, scoreDocument } from './0c-score.mjs';

// A made-up syllabus. Curly quotes, a long dash and odd spacing, as PDFs have them.
const source = `Midterm 1 (20%):   Tuesday, October 6, in class
Midterm 2 (20%): Thursday \u2014 November 12
The \u201cReading Journal\u201d is due December 1.
Late work loses 10% per day.`;
const item = (id, title, date, quote, type = 'exam') => ({ id, type, title, date, time: null, date_kind: 'stated', weight_percent: 20, count: 1, quote, page: 1 });
const answer = {
  format_version: 1, id: 'syllabus-01', kind: 'syllabus', source_file: 'source.pdf',
  term: { starts_on: '2026-08-24', ends_on: '2026-12-18' }, posted_on: null, checked_by_user: true,
  items: [
    item('m1', 'Midterm 1', '2026-10-06', 'Midterm 1 (20%): Tuesday, October 6, in class'),
    item('m2', 'Midterm 2', '2026-11-12', 'Midterm 2 (20%): Thursday - November 12'),
    item('journal', 'Reading Journal', '2026-12-01', 'The "Reading Journal" is due December 1.', 'assignment'),
  ],
  policies: [{ type: 'late_work', summary: '10% a day', quote: 'Late work loses 10% per day.', page: 1 }],
  date_changes: [], missing: [],
};
const perfect = () => ({ items: answer.items.map((one) => ({ ...one, uncertain: false })), policies: answer.policies, date_changes: [] });
const withItem = (index, change) => { const model = perfect(); model.items[index] = { ...model.items[index], ...change }; return model; };
const score = (model) => scoreDocument(answer, model, source);

test('a correct run passes', () => {
  const result = score(perfect());
  assert.equal(result.found, 3);
  assert.equal(result.policies, '1/1');
  assert.equal(result.isPass, true);
});

test('a wrong date fails', () => {
  const result = score(withItem(0, { date: '2026-10-07' }));
  assert.equal(result.wrongDate, 1);
  assert.equal(result.isPass, false);
});

test('a wrong date marked uncertain passes and is counted', () => {
  const result = score(withItem(0, { date: '2026-10-07', uncertain: true }));
  assert.deepEqual([result.flagged, result.wrongDate, result.isPass], [1, 0, true]);
});

test('a missed item fails', () => {
  const model = perfect();
  model.items.pop();
  assert.equal(score(model).missed, 1);
  assert.equal(score(model).isPass, false);
});

test('a missed midterm is not hidden by the other midterm', () => {
  const model = perfect();
  model.items.splice(1, 1);
  assert.deepEqual(score(model).rows.map((row) => row.result), ['found', 'missed', 'found']);
});

test('an invented item is counted, and does not fail the run', () => {
  const model = perfect();
  model.items.push({ ...item('x', 'Group presentation', null, ''), uncertain: false });
  assert.deepEqual([score(model).invented, score(model).isPass], [1, true]);
});

test('a dated item with a made-up quote fails', () => {
  const result = score(withItem(0, { quote: 'Midterm 1 is on October 6' }));
  assert.deepEqual([result.fakeQuotes, result.isPass], [1, false]);
});

test('an empty quote is never real', () => assert.equal(isRealQuote('  ', source), false));

test('a wrong type on a found item is reported, but is not a miss', () => {
  const result = score(withItem(2, { type: 'project' }));
  assert.deepEqual([result.wrongType, result.missed, result.isPass], [1, 0, true]);
});

test('a differently worded title is matched by type and date', () => {
  assert.equal(score(withItem(0, { title: 'First in-class test' })).found, 3);
});

test('similar titles go to their best partner in any order', () => {
  const model = perfect();
  model.items.reverse();
  assert.equal(score(model).found, 3);
});

test('a changed date is scored on the new date', () => {
  const change = { title: 'Essay 2', old_date: null, new_date: '2026-10-09', quote: 'Tuesday, October 6', page: 1 };
  const announcement = { ...answer, items: [], policies: [], date_changes: [change] };
  assert.equal(scoreDocument(announcement, { date_changes: [change] }, source).isPass, true);
  assert.equal(scoreDocument(announcement, { date_changes: [{ ...change, new_date: '2026-10-10' }] }, source).wrongDate, 1);
});

test('a document with nothing in it passes on an empty answer', () => {
  const empty = { ...answer, items: [], policies: [] };
  assert.equal(scoreDocument(empty, { items: [], policies: [], date_changes: [] }, source).isPass, true);
});

test('a good answer list is valid, and each mistake is named', () => {
  assert.deepEqual(checkAnswer(answer, source), []);
  const broken = structuredClone(answer);
  broken.items[0].date = '2026-02-30';
  broken.items[1].id = 'm1';
  broken.items[2].quote = 'not in the text';
  broken.checked_by_user = false;
  const problems = checkAnswer(broken, source).join('\n');
  for (const part of [/2026-02-30/, /used twice/, /items\[2\]: the quote/, /checked_by_user/]) assert.match(problems, part);
});

test('the context is always big enough, and a document that is too long is refused', () => {
  assert.equal(contextSizeFor(3000), 8192);
  assert.equal(contextSizeFor(30_000), 16384);
  assert.throws(() => contextSizeFor(100_000), /too long/);
});

test('pages keep their numbers', () => assert.equal(withPageNumbers('one\ftwo\f'), '[Page 1]\none\n\n[Page 2]\ntwo'));
