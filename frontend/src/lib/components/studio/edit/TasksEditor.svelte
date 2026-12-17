<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import { label } from '#lib/studio.ts';
	import type { TaskKind, WorksheetTask } from '#lib/studio-types.ts';
	import LinesField from './LinesField.svelte';
	import NumberField from './NumberField.svelte';
	import TextField from './TextField.svelte';

	/** Tasks of the worksheet or of the adapted version (Phase 22: with the pilot teacher's part, minutes and
	 * points). `prefix` keeps the field ids apart. */
	let { tasks = $bindable(), prefix }: { tasks: WorksheetTask[]; prefix: string } = $props();

	const KINDS: TaskKind[] = ['worked', 'guided', 'independent'];
	const PARTS = ['A', 'B', 'C', ''] as const;
</script>

{#each tasks as task, i (i)}
	<fieldset>
		<legend>{t('studio.taskNo', { n: i + 1 })}</legend>
		<div class="row">
			<div class="field">
				<label for="{prefix}-{i}-kind">{t('studio.taskKind')}</label>
				<select id="{prefix}-{i}-kind" bind:value={task.kind}>
					{#each KINDS as k (k)}<option value={k}>{label('task', k)}</option>{/each}
				</select>
			</div>
			<div class="field">
				<label for="{prefix}-{i}-part">{t('studio.taskPart')}</label>
				<select id="{prefix}-{i}-part" bind:value={() => task.part ?? '', (v) => (task.part = v)}>
					{#each PARTS as p (p)}<option value={p}>{t(`studio.part_${p}`)}</option>{/each}
				</select>
			</div>
			<NumberField bind:value={() => task.minutes ?? 0, (v) => (task.minutes = v)} id="{prefix}-{i}-min" label={t('studio.taskMinutes')} max={240} />
			<NumberField bind:value={() => task.points ?? 0, (v) => (task.points = v)} id="{prefix}-{i}-pts" label={t('studio.taskPoints')} max={100} />
		</div>
		<TextField bind:value={task.instruction} id="{prefix}-{i}-ins" label={t('studio.instruction')} area />
		<LinesField bind:value={task.steps} id="{prefix}-{i}-steps" label={t('studio.taskStepsEdit')} />
		<LinesField bind:value={task.hints} id="{prefix}-{i}-hints" label={t('studio.taskHintsEdit')} />
		<TextField bind:value={task.answer} id="{prefix}-{i}-ans" label={t('studio.answer')} area />
		<NumberField bind:value={task.lines} id="{prefix}-{i}-lines" label={t('studio.answerLinesEdit')} max={40} />
	</fieldset>
{/each}

<style>
	.row { display: flex; flex-wrap: wrap; gap: 0 1rem; }
	.row > :global(.field) { flex: 1 1 9rem; }
</style>
