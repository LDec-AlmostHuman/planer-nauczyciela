// Phase 21 (2026-12-10): "Asystent AI" - which assistant writes the lessons (Bielik / the
// portal's model, or Claude / ChatGPT with the school's or teacher's own API key), and jobs that
// wait for the provider's limit or credit.
import { api } from './api';

/** Phase 22: `chat` - the teacher's own ChatGPT or Claude chat (copy and paste, no key). */
export type ProviderId = 'local' | 'anthropic' | 'openai' | 'chat' | 'gemini';

/** A stored setting as the page sees it - never the key itself. */
export interface AiShown {
	provider: ProviderId;
	model: string;
	key_hint: string;
}

export interface AiSettings {
	kit: boolean;
	/** Kit started for `local` (Bielik), `cloud` (Claude / OpenAI, no model downloaded) or
	 * (Phase 22) `chat` (the teacher's own chat, no model, no key). */
	kit_ai: 'local' | 'cloud' | 'chat';
	/** The portal can store keys (AI_KEY_SECRET set). */
	keys_storable: boolean;
	school: AiShown | null;
	own: AiShown | null;
	effective: ProviderId;
	/** Phase 27: the kit waits for a Claude or ChatGPT key - nobody writes the lessons yet. */
	key_missing?: boolean;
	can_edit_school: boolean;
	providers: { id: ProviderId; active: boolean }[];
}

export type Scope = 'own' | 'school';

export interface Paused {
	reason: 'rate_limit' | 'quota' | 'spend_limit';
	resume_at: string;
	jobs: number;
}

/** Default model per provider (shown when the teacher leaves the model empty). */
export const DEFAULT_MODEL: Record<string, string> = {
	anthropic: 'claude-opus-5-5',
	openai: 'gpt-5'
};

/** Where the provider's account is topped up ("Doładuj") and keys are made. */
export const BILLING_URL: Record<string, string> = {
	anthropic: 'https://platform.claude.com/settings/billing',
	openai: 'https://platform.openai.com/settings/organization/billing/overview'
};
export const KEYS_URL: Record<string, string> = {
	anthropic: 'https://platform.claude.com/settings/keys',
	openai: 'https://platform.openai.com/api-keys'
};

export const getAi = () => api<AiSettings>('GET', '/api/ai');

export const saveAi = (scope: Scope, body: { provider: ProviderId; model: string; key?: string }) =>
	api<{ ok: boolean; warning: string | null }>('PUT', `/api/ai/${scope}`, body);

export const clearAi = (scope: Scope) => api<{ ok: boolean }>('DELETE', `/api/ai/${scope}`);

export const checkKey = (provider: ProviderId, key?: string) =>
	api<{ ok: boolean; models?: string[]; error?: string }>('POST', '/api/ai/check', { provider, key });

export const pausedJobs = () => api<{ paused: Paused[] }>('GET', '/api/ai/paused');

export const resumeJobs = () => api<{ resumed: number }>('POST', '/api/ai/resume');
