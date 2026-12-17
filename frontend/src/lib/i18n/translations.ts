// All UI text lives here (Polish source + other languages). Components never hardcode copy.
import { en } from './en';
import { pl } from './pl';
import type { Messages } from './types';

export type Locale = 'pl' | 'en';
export const translations: Record<Locale, Messages> = { pl, en };

type Leaves<T, P extends string = ''> = {
	[K in keyof T & string]: T[K] extends string ? `${P}${K}` : Leaves<T[K], `${P}${K}.`>;
}[keyof T & string];

/** Every valid translation key, e.g. "licence.lockedTitle". */
export type TKey = Leaves<Messages>;

let locale: Locale = 'pl';

/** Change the UI language. */
export function setLocale(l: Locale): void {
	locale = l;
}

/** The UI language (number formats). */
export function currentLocale(): Locale {
	return locale;
}

/** Translate a key and fill `{name}` placeholders. */
export function t(key: TKey, params: Record<string, string | number> = {}): string {
	const [ns, k] = key.split('.') as [keyof Messages, string];
	const group = translations[locale][ns] as Record<string, string>;
	const text = group[k] ?? key;
	return text.replace(/\{(\w+)\}/g, (_, p: string) => String(params[p] ?? `{${p}}`));
}

/** Format an ISO date (YYYY-MM-DD) as D.MM.YYYY. */
export function fmtDate(iso: string | null | undefined): string {
	if (!iso) return '';
	const [y, m, d] = iso.split('-');
	return `${Number(d)}.${m}.${y}`;
}

/** Format an ISO date (YYYY-MM-DD) as a short day, D.MM. */
export function fmtDay(iso: string | null | undefined): string {
	if (!iso) return '';
	const [, m, d] = iso.split('-');
	return `${Number(d)}.${m}`;
}

/** Format an ISO timestamp as local D.MM.YYYY HH:MM (date and time kept on one line). */
export function fmtStamp(iso: string | null | undefined): string {
	if (!iso) return '';
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '';
	const p = (n: number) => String(n).padStart(2, '0');
	const day = fmtDate(`${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`);
	return `${day}\u00a0${p(d.getHours())}:${p(d.getMinutes())}`;
}
