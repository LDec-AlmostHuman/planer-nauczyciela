// Phase 22 (the pilot teacher's prototype: "Kopiuj polecenie → Otwórz ChatGPT → Wklej wynik"): a
// lesson prepared in the teacher's own ChatGPT or Claude chat. Its jobs wait (status `paste`)
// until the teacher copies the prompt into the chat and pastes the answer back; the answer goes
// through the same checks as a model's.
import { api } from './api';
import type { Design, MaterialKind, StudioJob } from './studio-types';

/** A job waiting for the chat's answer. */
export interface Waiting {
	id: string;
	stage: StudioJob['stage'];
	kind: MaterialKind | null;
	chat_error: string | null;
}

/** The prompt to copy: for all waiting materials (`pack`) or one job. */
export interface ChatPrompt {
	waiting: Waiting[];
	jobs: string[];
	pack: boolean;
	text: string | null;
}

/** What a paste gave: the materials taken for checking, and those the answer did not have. */
export interface Pasted {
	taken: string[];
	missing: string[];
}

/** The chats the teacher may use, opened in a new tab. */
export const CHATS = [
	{ id: 'chatgpt', name: 'ChatGPT', url: 'https://chatgpt.com/' },
	{ id: 'claude', name: 'Claude', url: 'https://claude.ai/new' }
] as const;

const base = (design: string) => `/api/studio/designs/${design}/chat`;

export const chatPrompt = (design: string, job?: string) =>
	api<ChatPrompt>('GET', job ? `${base(design)}?job=${encodeURIComponent(job)}` : base(design));

export const chatPaste = (design: string, text: string, job?: string) =>
	api<Pasted>('POST', base(design), job ? { text, job } : { text });

export const chatMode = (design: string, chat: boolean) =>
	api<Design>('POST', `${base(design)}/mode`, { chat });

/** The design's jobs waiting for the chat. */
export function waitingJobs(d: Design | null): StudioJob[] {
	return d?.jobs.filter((j) => j.status === 'paste') ?? [];
}
