// Phase 21 (2026-12-10): the page's list of material kinds (src/lib/studio-kinds.ts) is the same
// as the backend's registry (backend/crates/domain/src/studio/kinds.rs) - order and flags - so the
// two cannot drift apart when a kind is added.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ALL_KINDS, KEY_SOURCES, KINDS, MATERIAL_KINDS, STYLE_NOTE_MAX, STYLE_PRESETS, forPupils, isGenerated, packChoices } from '../src/lib/studio-kinds.ts';

/** The backend's KINDS table: each `Kind { ... ..kind("code", ...) }` block with its flags. */
function backendKinds() {
	const src = readFileSync(new URL('../../backend/crates/domain/src/studio/kinds.rs', import.meta.url), 'utf8');
	const table = src.slice(src.indexOf('pub const KINDS'), src.indexOf('];', src.indexOf('pub const KINDS')));
	return table
		.split('Kind {')
		.slice(1)
		.map((block) => ({
			code: block.match(/\.\.kind\("(\w+)"/)[1],
			default: /default: true/.test(block),
			offered: !/offered: false/.test(block),
			generated: !/generated: false/.test(block),
			multimedia: /multimedia: true/.test(block),
			pupils: !/pupils: false/.test(block)
		}));
}

test('the page lists the same kinds as the backend, in the same order and with the same flags', () => {
	assert.deepEqual(KINDS, backendKinds());
});

test("the pilot teacher's default pack and the choices for a new lesson", () => {
	// Phase 22: the "Pakiet lekcji" of the pilot teacher's prototype; the quiz became optional.
	assert.deepEqual(MATERIAL_KINDS, ['scenario', 'presentation', 'worksheet', 'answer_key', 'note', 'examples', 'exit_ticket', 'adapted']);
	assert.equal(ALL_KINDS.length, 13);
	assert.ok(packChoices(false).includes('quiz'));
	// The vademecum is kept for older lessons only; the animation needs the multimedia feature.
	assert.ok(!packChoices(false).includes('vademecum'));
	assert.ok(!packChoices(false).includes('animation'));
	assert.ok(packChoices(true).includes('animation'));
	assert.ok(packChoices(false).includes('spreadsheet'));
	assert.ok(!isGenerated('answer_key') && isGenerated('test') && !isGenerated('film'));
	// Phase 22: what the pupils get; the scenario, the key, the quiz and the test stay with the teacher.
	assert.ok(forPupils('adapted') && forPupils('worksheet') && !forPupils('scenario') && !forPupils('quiz'));
});

test("the answer key's sources are the backend's", () => {
	const src = readFileSync(new URL('../../backend/crates/domain/src/studio/materials_more.rs', import.meta.url), 'utf8');
	const table = src.slice(src.indexOf('pub const KEY_SOURCES'), src.indexOf('];', src.indexOf('pub const KEY_SOURCES')));
	assert.deepEqual(KEY_SOURCES, [...table.matchAll(/"(\w+)"/g)].map((m) => m[1]));
});

test('the wzór presets are the backend\'s, the usual layout first', () => {
	// Phase 21 (plan H7): `PRESETS` in backend/crates/domain/src/studio/styles.rs.
	const src = readFileSync(new URL('../../backend/crates/domain/src/studio/styles.rs', import.meta.url), 'utf8');
	const table = src.slice(src.indexOf('pub const PRESETS'), src.indexOf('];', src.indexOf('pub const PRESETS')));
	const backend = {};
	for (const [, kind, code] of table.matchAll(/\(\s*"(\w+)",\s*"(\w+)",/g)) (backend[kind] ??= []).push(code);
	assert.deepEqual(STYLE_PRESETS, backend);
	assert.equal(Number(src.match(/pub const NOTE_MAX: usize = (\d+);/)[1]), STYLE_NOTE_MAX);
	for (const codes of Object.values(STYLE_PRESETS)) assert.equal(codes[0], 'standard');
});
