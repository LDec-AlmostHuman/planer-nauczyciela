// Phase 22 (D1-D2, the pilot teacher's prototype: the pupils' side of): what goes on the pupils'
// page and how the offline page is put together. The page is drawn by the Svelte components in
// `components/pupil/page/` - the same ones the pupils' module of Phase 23 will show - with the one
// stylesheet `pupil-page.css`. Pure helpers only (no value imports), so the Node tests read them.

/**
 * The pupils' kinds in the order of the prototype's tabs (notatka, przykłady, karta pracy,
 * prezentacja, powtórka), then the spreadsheet and the animation. The scenario, the answer key,
 * the quiz and the test stay with the teacher (`forPupils` in studio-kinds.ts); the adapted
 * version has its own page.
 */
export const PUPIL_ORDER = [
	'note',
	'vademecum',
	'examples',
	'worksheet',
	'presentation',
	'exit_ticket',
	'spreadsheet',
	'animation'
] as const;

/** The pupils' page of the pack, or (`adapted`) the page of the adapted version. */
export function pupilKinds(kinds: string[], adapted: boolean): string[] {
	if (adapted) return kinds.includes('adapted') ? ['adapted'] : [];
	return PUPIL_ORDER.filter((k) => kinds.includes(k));
}

/** A worksheet task as the pupils' sheet prints it - the rules of the pupils' DOCX
 * (`export::studio::docx_sheets::tasks`): steps except for independent tasks, hints except for
 * the worked example, lines to write on except for it (at least three). Never the answer. */
export function taskLayout(kind: string, lines: number): { steps: boolean; hints: boolean; lines: number } {
	return {
		steps: kind !== 'independent',
		hints: kind !== 'worked',
		lines: kind === 'worked' ? 0 : Math.min(Math.max(lines, 3), 12)
	};
}

/** A spreadsheet row as the pupils get it: formulas ("=...") are theirs to write. */
export function pupilCells(row: string[]): string[] {
	return row.map((c) => (c.trim().startsWith('=') ? '' : c));
}

const ESC: Record<string, string> = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' };
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ESC[c]);

/**
 * The offline page: one HTML file with its stylesheet inside and nothing to fetch - no scripts,
 * fonts, images or links outside the page - so it opens without the internet and prints on A4.
 * `body` is the rendered page; Svelte's markers (`<!---->`) are dropped.
 */
export function offlinePage(p: { lang: string; title: string; css: string; body: string }): string {
	const body = p.body.replace(/<!--[\s\S]*?-->/g, '');
	return `<!doctype html>
<html lang="${esc(p.lang)}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="Planer nauczyciela">
<title>${esc(p.title)}</title>
<style>
${p.css}
</style>
</head>
<body>
${body}
</body>
</html>
`;
}

const PL: Record<string, string> = { ą: 'a', ć: 'c', ę: 'e', ł: 'l', ń: 'n', ó: 'o', ś: 's', ź: 'z', ż: 'z' };

/** File name of the download: "uczen-..." or "uczen-prosty-jezyk-..." and the topic. */
export function pupilFileName(topic: string, adapted: boolean): string {
	const slug = topic
		.toLowerCase()
		.replace(/[ąćęłńóśźż]/g, (c) => PL[c])
		.normalize('NFKD')
		.replace(/[^a-z0-9]+/g, '-')
		.replace(/^-+|-+$/g, '')
		.slice(0, 60)
		.replace(/-+$/, '');
	return `${adapted ? 'uczen-prosty-jezyk' : 'uczen'}${slug ? `-${slug}` : ''}.html`;
}
