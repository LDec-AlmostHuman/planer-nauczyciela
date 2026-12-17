<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';

	/** Phase 22: a small table edited as lines with cells separated by a tab (the case study's
	 * data), so a range copied from Excel or LibreOffice pastes straight in. Tab types a cell
	 * break; Esc, then Tab, leaves the field (no keyboard trap) - as in the spreadsheet editor. */
	let { value = $bindable(), id, label }: { value: string[][]; id: string; label: string } = $props();

	const asText = (rows: string[][]) => rows.map((r) => r.join('\t')).join('\n');
	const fromText = (v: string) => (v.trim() ? v.split('\n').map((line) => line.split('\t')) : []);
	let leave = false;

	function key(e: KeyboardEvent & { currentTarget: HTMLTextAreaElement }) {
		if (e.key === 'Escape') {
			leave = true;
			return;
		}
		if (e.key !== 'Tab' || e.shiftKey || leave) {
			leave = false;
			return;
		}
		e.preventDefault();
		const el = e.currentTarget;
		el.setRangeText('\t', el.selectionStart, el.selectionEnd, 'end');
		value = fromText(el.value);
	}
</script>

<div class="field">
	<label for={id}>{label}</label>
	<textarea {id} spellcheck="false" aria-describedby="{id}-tab" bind:value={() => asText(value), (v) => (value = fromText(v))} onkeydown={key}></textarea>
	<p class="muted hint" id="{id}-tab">{t('studio.sheetTabHint')}</p>
</div>

<style>
	.hint { font-size: 0.85rem; }
	textarea { min-height: 7rem; font-family: ui-monospace, monospace; tab-size: 12; white-space: pre; overflow-x: auto; }
</style>
