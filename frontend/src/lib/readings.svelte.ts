// Set readings (lektury): the catalogue is loaded once from /api/reference and shared by all views.
import { api } from './api';
import type { Lesson, Reading, Reference } from './types';

export const readingStore = $state<{ list: Reading[]; loaded: boolean }>({ list: [], loaded: false });

let pending: Promise<void> | null = null;

/** Load the catalogue once; later calls reuse the same request. A failed load may be retried. */
export function loadReadings(): Promise<void> {
	pending ??= api<Reference>('GET', '/api/reference').then(
		(r) => {
			readingStore.list = r.readings ?? [];
			readingStore.loaded = true;
		},
		(e: unknown) => {
			pending = null;
			throw e;
		}
	);
	return pending;
}

/** Reading for a code, if it is in the catalogue. */
export function findReading(code: string | null | undefined): Reading | undefined {
	return code ? readingStore.list.find((r) => r.code === code) : undefined;
}

/** Readings used by the lessons, in lesson order, each one only once. */
export function readingsOf(lessons: Lesson[]): Reading[] {
	const codes = [...lessons].sort((a, b) => a.seq - b.seq).map((l) => l.reading);
	const unique = [...new Set(codes.filter((c): c is string => !!c))];
	return unique.map((c) => findReading(c)).filter((r): r is Reading => !!r);
}
