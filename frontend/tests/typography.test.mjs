// Unit tests for src/lib/typography.ts (Phase 14), run with Node's own test runner (type
// stripping, no extra dependencies):  npm test   (in the node dev container, /src/frontend).
// The cases are shared with the Rust rule (backend/crates/domain/src/typography/tests.rs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { polish, NBSP } from '../src/lib/typography.ts';

const cases = JSON.parse(readFileSync(new URL('../../data/typography-cases.json', import.meta.url), 'utf8'));

test('shared cases match the Rust rule', () => {
	assert.ok(cases.length > 10);
	for (const [input, expected] of cases) assert.equal(polish(input), expected, JSON.stringify(input));
});

test('polish is idempotent', () => {
	const once = polish('i w domu - 45 min, nr 5');
	assert.equal(polish(once), once);
	assert.ok(once.includes(NBSP));
});

test('text without spaces is returned as is', () => {
	assert.equal(polish('Inwokacja'), 'Inwokacja');
});
