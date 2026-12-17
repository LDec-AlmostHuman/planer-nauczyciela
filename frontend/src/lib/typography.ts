/**
 * Polish typography for everything the app displays (2026-11-04, Phase 14): ordinary spaces that
 * must not break a line become no-break spaces. Translations already carry them, but lesson
 * content (topics, AI materials, teachers' own texts, demo data) does not - so the rule runs on
 * the rendered page instead of on each component, and stored data stays plain (edit fields,
 * prompts and exports-from-data are unaffected; the backend applies the same rule to documents).
 *
 * Same rules as `backend/crates/domain/src/typography.rs`; both are tested against
 * `data/typography-cases.json`. A space becomes a no-break space when:
 * - it follows a single-letter word (a, i, o, u, w, z),
 * - it follows a common abbreviation (nr, np., ok., s., tj. ...),
 * - it sits between a number and the next word or unit ("45 min", "3 lekcje", "10 %"),
 * - it follows an ordinal number before a lower-case word ("od 12. minuty", "3. klasa"),
 * - it follows an initial and precedes a capital ("A. Mickiewicz"),
 * - it precedes a spaced dash ("lekcja - powtórka").
 */

export const NBSP = '\u00a0';

const SINGLE = new Set(Array.from('aiouwzAIOUWZ'));
const OPENING = new Set(['(', '[', '{', '„', '“', '"', '«', '‹', '‘', "'"]);
const DASHES = new Set(['-', '–', '—']);
const ABBREVIATIONS = new Set([
	'nr', 'np.', 'ok.', 's.', 'str.', 'tj.', 'tzw.', 'tzn.', 'św.', 'dr', 'prof.', 'pkt', 'ust.',
	'art.', 'ul.', 'godz.', 'ks.', '§'
]);

const isSpace = (c: string | undefined) => c !== undefined && /\s/u.test(c);
const isLetter = (c: string) => /\p{L}/u.test(c);
const isUpper = (c: string) => /\p{Lu}/u.test(c);
const isLower = (c: string) => /\p{Ll}/u.test(c);
const isDigit = (c: string) => c >= '0' && c <= '9';

/** Apply the no-break rules to one string. */
export function polish(text: string): string {
	if (!text.includes(' ')) return text;
	const chars = Array.from(text);
	return chars.map((c, i) => (c === ' ' && glue(chars, i) ? NBSP : c)).join('');
}

/** Should the space at `i` be a no-break space? */
function glue(chars: string[], i: number): boolean {
	const next = chars[i + 1];
	if (next === undefined || isSpace(next)) return false;
	const word = wordBefore(chars, i);
	if (word.length === 0) return false;
	const last = word[word.length - 1];
	if (word.length === 1 && SINGLE.has(last)) return true;
	if (ABBREVIATIONS.has(word.join('').toLowerCase())) return true;
	if (isDigit(last) && (isLetter(next) || next === '%')) return true;
	if (ordinal(word) && isLower(next)) return true;
	if (word.length === 2 && isUpper(word[0]) && word[1] === '.' && isUpper(next)) return true;
	return DASHES.has(next) && (chars[i + 2] === undefined || isSpace(chars[i + 2]));
}

/** "12." - an ordinal number (a sentence ending in a number is followed by a capital instead). */
function ordinal(word: string[]): boolean {
	return word.length >= 2 && word[word.length - 1] === '.' && word.slice(0, -1).every(isDigit);
}

/** The word that ends right before position `i`, without opening punctuation. */
function wordBefore(chars: string[], i: number): string[] {
	let start = i;
	while (start > 0 && !isSpace(chars[start - 1]) && !OPENING.has(chars[start - 1])) start--;
	return chars.slice(start, i);
}

// Text the browser must keep exactly as typed: code, editable fields, select options (an option
// without a value attribute submits its text). `data-plain` opts any other element out.
const SKIP = new Set(['SCRIPT', 'STYLE', 'TEXTAREA', 'PRE', 'CODE', 'KBD', 'SAMP', 'NOSCRIPT', 'OPTION']);

function skipped(node: Node): boolean {
	for (let el = node.parentElement; el; el = el.parentElement) {
		if (SKIP.has(el.tagName.toUpperCase()) || el.isContentEditable || el.hasAttribute('data-plain')) return true;
	}
	return false;
}

/** Fix one text node (idempotent, so the observer never loops on its own changes). */
function fixText(node: Text) {
	const value = node.nodeValue;
	if (!value || !value.includes(' ')) return;
	const fixed = polish(value);
	if (fixed !== value && !skipped(node)) node.nodeValue = fixed;
}

function fixTree(root: Node) {
	if (root.nodeType === Node.TEXT_NODE) return fixText(root as Text);
	if (root.nodeType !== Node.ELEMENT_NODE) return;
	const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
	for (let n = walker.nextNode(); n; n = walker.nextNode()) fixText(n as Text);
}

/**
 * Keep every text under `root` typographically correct, including text rendered later. Svelte
 * writes text nodes from its own cached values, so changing `nodeValue` here never confuses it;
 * when Svelte replaces a text, the observer fixes the new one. Returns a stop function.
 */
export function observeTypography(root: HTMLElement = document.body): () => void {
	fixTree(root);
	const observer = new MutationObserver((records) => {
		for (const r of records) {
			if (r.type === 'characterData') fixText(r.target as Text);
			else r.addedNodes.forEach(fixTree);
		}
	});
	observer.observe(root, { childList: true, characterData: true, subtree: true });
	return () => observer.disconnect();
}
