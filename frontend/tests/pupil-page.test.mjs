// Phase 22 (D4): the pupils' page - no teacher-only material, nothing to fetch (it opens
// offline), A4 print rules; and the pupils' components never read a teacher-only field.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { PUPIL_ORDER, offlinePage, pupilCells, pupilFileName, pupilKinds, taskLayout } from '../src/lib/pupil-page.ts';
import { ALL_KINDS, forPupils } from '../src/lib/studio-kinds.ts';

const TEACHER = ['scenario', 'answer_key', 'quiz', 'test'];
const css = readFileSync(new URL('../src/lib/pupil-page.css', import.meta.url), 'utf8');

test('the pupils\' page has every pupils\' kind and no teacher kind', () => {
	assert.deepEqual(ALL_KINDS.filter((k) => !forPupils(k)).sort(), [...TEACHER].sort());
	for (const k of ALL_KINDS.filter(forPupils)) {
		assert.ok(k === 'adapted' || PUPIL_ORDER.includes(k), `${k} is missing from the pupils' page`);
	}
	assert.deepEqual(pupilKinds(ALL_KINDS, false), ['note', 'vademecum', 'examples', 'worksheet', 'presentation', 'exit_ticket', 'spreadsheet', 'animation']);
	assert.deepEqual(pupilKinds(['scenario', 'worksheet', 'answer_key', 'note', 'quiz', 'test', 'adapted'], false), ['note', 'worksheet']);
	assert.deepEqual(pupilKinds(ALL_KINDS, true), ['adapted']);
	assert.deepEqual(pupilKinds(['note'], true), []);
});

test('worksheet tasks as the pupils\' DOCX: no answers, lines to write on', () => {
	assert.deepEqual(taskLayout('worked', 4), { steps: true, hints: false, lines: 0 });
	assert.deepEqual(taskLayout('guided', 1), { steps: true, hints: true, lines: 3 });
	assert.deepEqual(taskLayout('independent', 6), { steps: false, hints: true, lines: 6 });
	assert.equal(taskLayout('independent', 40).lines, 12);
	assert.deepEqual(pupilCells(['Cena', '12', '=B2*1.23', ' =SUMA(A1:A3)']), ['Cena', '12', '', '']);
});

test('the pupils\' components never read a teacher-only field', () => {
	const dir = new URL('../src/lib/components/pupil/page/', import.meta.url);
	const files = readdirSync(dir).filter((f) => f.endsWith('.svelte'));
	assert.ok(files.length >= 10);
	// The answer of a task or a case-study question, the slides' speaker notes, the check
	// question's correct option and feedback, the scenario and the teacher's item tools.
	const banned = [/\.answer\b/, /\.notes\b/, /\.feedback\b/, /correctOption/, /expected_answers/, /typical_mistakes/, /ItemTools/, /ScenarioContent|QuizContent|TestContent/];
	for (const f of files) {
		const src = readFileSync(new URL(f, dir), 'utf8');
		for (const b of banned) assert.ok(!b.test(src), `${f} reads ${b}`);
	}
});

test('the offline page fetches nothing and prints on A4', () => {
	const html = offlinePage({ lang: 'pl', title: 'Ceny & "promocje" <b>', css, body: '<article class="pp"><!----><h1>Temat</h1><!--[--><p>x</p><!--]--></article>' });
	assert.ok(html.startsWith('<!doctype html>'));
	assert.match(html, /<meta charset="utf-8">/);
	assert.match(html, /<title>Ceny &amp; &quot;promocje&quot; &lt;b&gt;<\/title>/);
	assert.ok(!html.includes('<!--'), 'Svelte markers are dropped');
	assert.ok(!/<script|<link|<img|<iframe|\ssrc=|@import|url\(|https?:\/\//i.test(html), 'nothing outside the page');
	// A4 with the DOCX margins, each material on its own page, nothing cut at the edge.
	assert.match(css, /@page\s*\{\s*size:\s*A4;\s*margin:\s*16mm;\s*\}/);
	const print = css.slice(css.indexOf('@media print'));
	assert.match(print, /\.pp-part \+ \.pp-part \{ break-before: page; \}/);
	assert.match(print, /max-width: none/);
	assert.match(print, /table-layout: fixed/);
	assert.match(css, /overflow-wrap: anywhere/);
});

test('download names', () => {
	assert.equal(pupilFileName('Źródła danych: pierwotne i wtórne', false), 'uczen-zrodla-danych-pierwotne-i-wtorne.html');
	assert.equal(pupilFileName('Ankieta', true), 'uczen-prosty-jezyk-ankieta.html');
	assert.equal(pupilFileName('???', false), 'uczen.html');
});
