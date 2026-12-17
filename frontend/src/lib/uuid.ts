// 2026-12-11 (Phase 23 Stage 2, H5): `crypto.randomUUID` exists only in a secure context (HTTPS or
// localhost). Planer opened by its address on the network over plain HTTP (the demo at
// 192.168.1.10, a kit opened from another computer) has no `randomUUID`, so "Zaproponuj" in the
// lesson editor and in the homework review stopped with "crypto.randomUUID is not a function" and
// never reached the server. `getRandomValues` works in every context.

/** A random UUID (version 4). */
export function newId(): string {
	if (typeof crypto.randomUUID === 'function') return crypto.randomUUID();
	const b = crypto.getRandomValues(new Uint8Array(16));
	b[6] = (b[6] & 0x0f) | 0x40;
	b[8] = (b[8] & 0x3f) | 0x80;
	const h = Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');
	return `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
}
