// Phase 22 (B5, the pilot teacher's prototype: the rozkład in the teacher's own ChatGPT or Claude chat): the
// year plan's jobs - the outline, the lessons of each dział - wait (status `paste`) until the
// teacher copies the prompt into the chat and pastes the answer back; the answer goes through the
// same checks as a model's. The studio's chat (`studio-chat.ts`) works the same way.
import { api } from './api';
import { t } from './i18n/translations';
import type { Job, Programme, Unit } from './programme-types';
import type { Pasted } from './studio-chat';
import { codeJob, type WaitingJob } from './plan-chat-kinds';

/** The prompt to copy: for every waiting dział (`pack`) or one job. */
export interface PlanChatPrompt {
	jobs: string[];
	pack: boolean;
	text: string | null;
}

const base = (programme: string) => `/api/programmes/${programme}/chat`;

export const planChatPrompt = (programme: string, job?: string) =>
	api<PlanChatPrompt>('GET', `${base(programme)}/prompt${job ? `?job=${encodeURIComponent(job)}` : ''}`);

export const planChatPaste = (programme: string, text: string, job?: string) =>
	api<Pasted>('POST', `${base(programme)}/paste`, job ? { text, job } : { text });

/** The plan's jobs waiting for the chat. */
export function planWaiting(p: Programme | null): Job[] {
	return p?.jobs.filter((j) => j.status === 'paste') ?? [];
}

/** A waiting job as the teacher sees it: the outline, "Dział 2: title", or (2026-12-11) the
 * dział's unit materials, "Materiały do działu 2: title". */
export function planJobName(j: WaitingJob, units: Unit[]): string {
	if (j.stage === 'outline' || j.unit_index === null) return t('programme.chatOutline');
	const u = units.find((x) => x.index === j.unit_index);
	// Phase 25 B6: "Wymagania do działu 2: title" for a plan moved onto the new podstawa.
	const key =
		j.stage === 'materials'
			? 'programme.chatUnitMaterials'
			: j.stage === 'requirements'
				? 'programme.chatUnitRequirements'
				: 'programme.chatUnit';
	return t(key, { i: j.unit_index, title: u?.title ?? '' });
}

/** A code from the paste's answer ("outline", "dzial_2", "materialy_2") as the teacher sees it. */
export function pastedName(code: string, units: Unit[]): string {
	return planJobName(codeJob(code), units);
}
