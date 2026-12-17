// Phase 22 (2026-12-10), B7: whose key pays for generation - the cost tick shows only then.
import type { AiSettings } from './ai';

/** Providers billed per request on an API key. Bielik (`local`) and the teacher's chat are free. */
export const PAID: ReadonlySet<string> = new Set(['anthropic', 'openai', 'gemini']);

/** Whose key pays for generation: `null` - nobody (Bielik, the chat). */
export type Payer = 'own' | 'school' | null;

/** The teacher's own setting wins over the school's (as the portal's `effective`). */
export function payer(s: Pick<AiSettings, 'effective' | 'own'>): Payer {
	if (!PAID.has(s.effective)) return null;
	return s.own ? 'own' : 'school';
}
