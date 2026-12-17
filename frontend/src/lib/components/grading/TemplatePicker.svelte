<script lang="ts">
	import type { ScaleInput } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';

	/** Templates from GET /api/grading/templates - only a starting point, nothing applies until saved. */
	let { templates, onload }: { templates: ScaleInput[]; onload: (s: ScaleInput) => void } = $props();

	let chosen = $state(0);
</script>

{#if templates.length}
	<div class="pick">
		<div class="field">
			<label for="sc-template">{t('grading.template')}</label>
			<select id="sc-template" bind:value={chosen}>
				{#each templates as tpl, i (i)}<option value={i}>{tpl.name}</option>{/each}
			</select>
		</div>
		<button type="button" class="btn secondary" onclick={() => templates[chosen] && onload(templates[chosen])}>
			{t('grading.templateLoad')}
		</button>
	</div>
{/if}

<style>
	.pick { display: flex; flex-wrap: wrap; gap: 0 0.75rem; align-items: end; }
	.pick .field { flex: 1 1 16rem; }
	.pick .btn { margin-bottom: 0.9rem; }
</style>
