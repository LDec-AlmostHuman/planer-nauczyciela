// Typographic book covers for set readings: colour scheme per code and title layout (pure helpers).
// The drawing itself lives in components/readings/ReadingCover.svelte (SVG viewBox 200 x 300).

/** Palette for readings without a named scheme; the colours are defined in ReadingCover's styles. */
const PALETTE = ['navy', 'plum', 'ochre', 'slate', 'teal', 'ink'] as const;

export type CoverScheme = 'green' | 'crimson' | (typeof PALETTE)[number];

/** Showcase readings get hand-picked schemes. */
const NAMED: Record<string, CoverScheme> = { pan_tadeusz: 'green', balladyna: 'crimson' };

/** Deterministic colour scheme for a reading code. */
export function coverScheme(code: string): CoverScheme {
	const named = NAMED[code];
	if (named) return named;
	let h = 0;
	for (const ch of code) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
	return PALETTE[h % PALETTE.length];
}

/**
 * Title split into at most `max` lines of about `width` characters, greedily by words.
 * Short words (up to 3 characters, e.g. "Pan", "cz.", "i") stay with the next word,
 * so a line never ends with a hanging preposition or abbreviation.
 */
export function wrapTitle(title: string, width = 11, max = 3): string[] {
	const words = title.split(/\s+/).filter(Boolean);
	const units: string[] = [];
	for (let i = 0; i < words.length; i++) {
		let unit = words[i];
		while (unit.length <= 3 && i + 1 < words.length) unit = `${unit} ${words[++i]}`;
		units.push(unit);
	}
	const lines: string[] = [];
	for (const unit of units) {
		const last = lines.length - 1;
		if (last >= 0 && (lines[last].length + 1 + unit.length <= width || lines.length === max)) {
			lines[last] = `${lines[last]} ${unit}`;
		} else lines.push(unit);
	}
	return lines;
}

export interface TitleLayout {
	lines: string[];
	/** Font size in viewBox units. */
	size: number;
	/** Baseline of the first line. */
	y: number;
	/** Distance between baselines. */
	lineHeight: number;
}

/** Title lines with a font size that fits the frame, vertically centred on the cover. */
export function titleLayout(title: string, centre = 150): TitleLayout {
	const lines = wrapTitle(title);
	const longest = Math.max(1, ...lines.map((l) => l.length));
	const cap = lines.length > 2 ? 26 : 30;
	const size = Math.max(14, Math.min(cap, Math.floor(150 / (longest * 0.55))));
	const lineHeight = Math.round(size * 1.15);
	const y = Math.round(centre - ((lines.length - 1) * lineHeight) / 2 + size * 0.35);
	return { lines, size, y, lineHeight };
}
