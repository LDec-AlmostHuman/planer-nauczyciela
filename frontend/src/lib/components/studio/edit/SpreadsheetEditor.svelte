<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { SpreadsheetContent } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import TextField from './TextField.svelte';

	/** Phase 21: the spreadsheet - tasks, and each sheet's rows as lines with cells separated by a
	 * tab, so a range copied from Excel or LibreOffice pastes straight in. */
	let { content = $bindable() }: { content: SpreadsheetContent } = $props();

	const asText = (rows: string[][]) => rows.map((r) => r.join('\t')).join('\n');
	const fromText = (v: string) => v.split('\n').map((line) => line.split('\t'));
	/** Esc lets the next Tab leave the field (no keyboard trap). */
	let leave = false;

	function key(e: KeyboardEvent & { currentTarget: HTMLTextAreaElement }, i: number) {
		if (e.key === 'Escape') {
			leave = true;
			return;
		}
		if (e.key !== 'Tab' || e.shiftKey || leave) {
			leave = false;
			return;
		}
		// A tab types a cell break instead of leaving the field.
		e.preventDefault();
		const el = e.currentTarget;
		el.setRangeText('\t', el.selectionStart, el.selectionEnd, 'end');
		content.sheets[i].rows = fromText(el.value);
	}
</script>

<TextField bind:value={content.title} id="sh-title" label={t('studio.materialTitle')} />
<LinesField bind:value={content.tasks} id="sh-tasks" label={t('studio.sheetTasks')} />
<p class="muted hint">{t('studio.sheetFormulaHint')}</p>
{#each content.sheets as sh, i (i)}
	<fieldset>
		<legend>{t('studio.sheetNo', { n: i + 1 })}</legend>
		<TextField bind:value={sh.name} id="sh-{i}-name" label={t('studio.sheetName')} />
		<div class="field">
			<label for="sh-{i}-rows">{t('studio.sheetRows')}</label>
			<textarea
				id="sh-{i}-rows"
				spellcheck="false"
				aria-describedby="sh-{i}-tab"
				bind:value={() => asText(sh.rows), (v) => (sh.rows = fromText(v))}
				onkeydown={(e) => key(e, i)}
			></textarea>
			<p class="muted hint" id="sh-{i}-tab">{t('studio.sheetTabHint')}</p>
		</div>
	</fieldset>
{/each}

<style>
	.hint { font-size: 0.85rem; }
	textarea { min-height: 10rem; font-family: ui-monospace, monospace; tab-size: 12; white-space: pre; overflow-x: auto; }
</style>
