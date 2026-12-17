// Phase 27: what "Popraw" changed (src/lib/studio-changes.ts); links that open only here.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hasChanges, proposalChanges } from '../src/lib/studio-changes.ts';
import { opensOnlyHere } from '../src/lib/pupil-class.ts';

const p = () => ({ title: 'T', goal: 'G', success_criteria: ['a'], phases: [{ name: 'W', minutes: 5 }], pack_scope: ['presentation'] });

test('changed parts and added materials are named', () => {
	const after = { ...p(), phases: [{ name: 'W', minutes: 10 }], pack_scope: ['presentation', 'worksheet', 'spreadsheet'] };
	const c = proposalChanges(p(), after);
	assert.deepEqual(c, { parts: ['phases'], added: ['worksheet', 'spreadsheet'], removed: [] });
	assert.ok(hasChanges(c));
	assert.ok(!hasChanges(proposalChanges(p(), { ...p(), culture_refs: [] })));
});

test('a link for the pupils opens only here on a normal kit start', () => {
	assert.ok(opensOnlyHere('', '127.0.0.1') && opensOnlyHere('', 'localhost'));
	assert.ok(!opensOnlyHere('http://192.168.1.20:5191', '127.0.0.1'));
	assert.ok(!opensOnlyHere('', '192.168.1.10') && !opensOnlyHere('', 'planer.example.pl'));
});
