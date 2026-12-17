import { test } from 'node:test';
import assert from 'node:assert/strict';

test('a UUID also where crypto.randomUUID is missing (plain HTTP on the network)', async () => {
	const { newId } = await import('../src/lib/uuid.ts');
	const v4 = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
	assert.match(newId(), v4);
	const original = crypto.randomUUID;
	Object.defineProperty(crypto, 'randomUUID', { value: undefined, configurable: true });
	try {
		const ids = new Set(Array.from({ length: 200 }, () => newId()));
		assert.equal(ids.size, 200);
		for (const id of ids) assert.match(id, v4);
	} finally {
		Object.defineProperty(crypto, 'randomUUID', { value: original, configurable: true });
	}
});
