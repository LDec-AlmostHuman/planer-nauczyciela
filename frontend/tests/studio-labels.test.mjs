// Phase 27 (2026-12-14): the `studio` labels are merged from many files; a key in two of them lets
// the later one win unseen - the proposal's "Zatwierdź i utwórz materiały" read "Zatwierdź", and
// the exit ticket's "Powtórka" read "Przegląd AI".
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

for (const lang of ['pl', 'en'])
	test(`no studio label is defined twice (${lang})`, () => {
		const dir = new URL(`../src/lib/i18n/${lang}/`, import.meta.url);
		const seen = new Map();
		for (const f of readdirSync(dir).filter((n) => /^studio.*\.ts$/.test(n)))
			for (const [, key] of readFileSync(new URL(f, dir), 'utf8').matchAll(/^\t([A-Za-z_0-9]+):/gm)) {
				assert.ok(!seen.has(key), `${key}: ${seen.get(key)} and ${f}`);
				seen.set(key, f);
			}
		assert.ok(seen.size > 300);
	});
