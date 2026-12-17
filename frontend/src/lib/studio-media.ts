// Phase 12 - multimedia helpers (CR-03): the optional animation material and film details of links.
// COMPLIANCE-REVIEW: CR-03 - the animation is AI-made and voiced by the browser's own speech
// synthesis (no voice provider); films are only links with details, never fetched or embedded.
import { fmtDate, t } from './i18n/translations';
import type { AnimationContent, AnimationScene, Video } from './studio-types';

/** Every kind and the kinds to choose from (the animation only while multimedia is on) - Phase
 * 21: from the registry of kinds. */
export { ALL_KINDS, packChoices } from './studio-kinds';

/** Storyboard limits (the backend checks the same). */
export const SCENES_MIN = 6;
export const SCENES_MAX = 12;
export const SECONDS_MIN = 30;
export const SECONDS_MAX = 180;
/** A film checked longer ago than this needs a new check before the lesson. */
export const VIDEO_STALE_DAYS = 90;

/** Length of one scene in whole seconds (at least 1, so playback always moves on). */
export function sceneSeconds(s: AnimationScene): number {
	return Math.max(1, Math.floor(Number(s.seconds) || 0));
}

/** Total length of the animation in seconds. */
export function totalSeconds(c: AnimationContent): number {
	return c.scenes.reduce((sum, s) => sum + sceneSeconds(s), 0);
}

/** True when the number of scenes and the total length are inside the limits. */
export function animationInRange(c: AnimationContent): boolean {
	const n = c.scenes.length;
	const total = totalSeconds(c);
	return n >= SCENES_MIN && n <= SCENES_MAX && total >= SECONDS_MIN && total <= SECONDS_MAX;
}

/** A new empty scene for the editor. */
export function newScene(): AnimationScene {
	return { seconds: 10, narration: '', visual: '', on_screen_text: '' };
}

/** Seconds as "m:ss", e.g. 270 -> "4:30"; empty for a missing value. */
export function fmtClock(sec: number | null | undefined): string {
	if (sec === null || sec === undefined || !Number.isFinite(sec)) return '';
	const whole = Math.max(0, Math.round(sec));
	return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
}

/** "4:30", "1:02:03" or plain seconds "90" -> seconds; empty -> null; anything else -> NaN. */
export function parseClock(text: string): number | null {
	const v = text.trim();
	if (!v) return null;
	if (!/^\d+(:\d{1,2}){0,2}$/.test(v)) return NaN;
	const parts = v.split(':').map(Number);
	if (parts.slice(1).some((p) => p > 59)) return NaN;
	return parts.reduce((sum, p) => sum * 60 + p, 0);
}

/** Today as YYYY-MM-DD in local time. */
export function todayIso(): string {
	const d = new Date();
	const p = (n: number) => String(n).padStart(2, '0');
	return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** Days between an ISO date and today (local time). */
function daysSince(iso: string): number {
	const [y, m, d] = iso.split('-').map(Number);
	const then = new Date(y, (m || 1) - 1, d || 1).getTime();
	const [ty, tm, td] = todayIso().split('-').map(Number);
	return Math.round((new Date(ty, tm - 1, td).getTime() - then) / 86_400_000);
}

/** Warning for a film: never checked, or checked more than 90 days ago; null when fine. */
export function videoWarning(v: Video): string | null {
	if (!v.checked_on) return t('studio.videoUnchecked');
	return daysSince(v.checked_on) > VIDEO_STALE_DAYS ? t('studio.videoStale') : null;
}

/** "film 4:30, fragment 1:10-2:40, sprawdzono 12.10.2026" - only the parts that are known. */
export function videoSummary(v: Video): string {
	const parts = [v.duration_seconds ? t('studio.videoLength', { d: fmtClock(v.duration_seconds) }) : t('studio.videoFilm')];
	if (v.start != null || v.end != null)
		parts.push(t('studio.videoFragment', { from: fmtClock(v.start ?? 0), to: fmtClock(v.end ?? v.duration_seconds) }));
	if (v.checked_on) parts.push(t('studio.videoCheckedOn', { date: fmtDate(v.checked_on) }));
	return parts.join(', ');
}

/** Film details as typed in the form: times as "m:ss" text, the check date as YYYY-MM-DD. */
export interface VideoDraft {
	duration: string;
	start: string;
	end: string;
	checked_on: string;
}

export function videoDraft(v?: Video | null): VideoDraft {
	return { duration: fmtClock(v?.duration_seconds), start: fmtClock(v?.start), end: fmtClock(v?.end), checked_on: v?.checked_on ?? '' };
}

/** Film details for the API, or null when a time does not parse or the clip runs backwards. */
export function videoFromDraft(d: VideoDraft): Video | null {
	const [duration, start, end] = [d.duration, d.start, d.end].map(parseClock);
	if ([duration, start, end].some((x) => Number.isNaN(x))) return null;
	if (start !== null && end !== null && end <= start) return null;
	if (duration !== null && ((end ?? 0) > duration || (start ?? 0) > duration)) return null;
	return { duration_seconds: duration, start, end, checked_on: d.checked_on || null };
}
