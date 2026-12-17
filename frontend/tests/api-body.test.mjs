// 2026-12-12: an API answer whose body cannot be read is no answer (api-body.ts).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BodyUnreadable, readBody } from '../src/lib/api-body.ts';

test('a body cut off while loading throws instead of passing for {}', async () => {
	const body = new ReadableStream({
		start(c) {
			c.enqueue(new TextEncoder().encode('{"items": ['));
			c.error(new Error('aborted'));
		}
	});
	await assert.rejects(readBody(new Response(body, { status: 200 })), BodyUnreadable);
});

test('a whole body: JSON as it is, an empty or non-JSON one as {}', async () => {
	assert.deepEqual(await readBody(new Response('{"items":[],"seats":3}')), { items: [], seats: 3 });
	assert.deepEqual(await readBody(new Response(null, { status: 204 })), {});
	assert.deepEqual(await readBody(new Response('')), {});
	assert.deepEqual(await readBody(new Response('<html>')), {});
	assert.deepEqual(await readBody(new Response('{"error":"not_found"}', { status: 404 })), { error: 'not_found' });
});
