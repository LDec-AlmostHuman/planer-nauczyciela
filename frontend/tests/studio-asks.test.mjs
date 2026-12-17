// Phase 27: the wizard's word rule for a missing spreadsheet or tasks (src/lib/studio-asks.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { packLacks, wantsSpreadsheet } from '../src/lib/studio-asks.ts';

const PILOT = 'Tworzenie baz danych w kampanii reklamowej\nIndywidualna praca na komputerach, w programie exel';

test("the pilot teacher's request names a spreadsheet, however it is spelled", () => {
	for (const s of [PILOT, 'Ćwiczenia w arkuszu kalkulacyjnym', 'praca w Excelu']) assert.ok(wantsSpreadsheet(s), s);
	for (const s of ['bez Excela', 'Arkusz maturalny', 'Inwokacja', '']) assert.ok(!wantsSpreadsheet(s), s);
});

test('the pack is offered what it lacks, once', () => {
	const pack = ['scenario', 'presentation'];
	assert.deepEqual(packLacks(pack, ['exercises'], PILOT), ['spreadsheet']);
	assert.deepEqual(packLacks([...pack, 'spreadsheet'], ['exercises'], PILOT), []);
	assert.deepEqual(packLacks(pack, ['exercises'], 'Inwokacja'), ['worksheet']);
	assert.deepEqual(packLacks([...pack, 'worksheet'], ['exercises'], 'Inwokacja'), []);
	assert.deepEqual(packLacks(pack, [], 'Inwokacja'), []);
});
