<script lang="ts">
	import { untrack } from 'svelte';
	import { errorText } from '#lib/errors.ts';
	import { keyText, type HwTask } from '#lib/homework.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { TasksPage } from '#lib/versions.ts';
	import { correctTask, getTasks } from '#lib/versions-api.ts';

	/**
	 * Phase 23 Stage 3, step A5: a pupil's version of a homework to look at before approving - each
	 * task beside the class's, with the key, and "Popraw" to change its words by hand. The options,
	 * the points and the key are the class's. `locked` - the pupil has begun.
	 */
	let { base, number, id, locked }: { base: string; number: number; id: string; locked: boolean } = $props();

	let page = $state<TasksPage | null>(null);
	let error = $state('');
	let editing = $state<number | null>(null);
	let text = $state('');
	let steps = $state('');
	let hints = $state('');
	let busy = $state(false);

	// As one value: the list reading itself again with the same version does not load this again.
	const what = $derived(`${base}/${number}/${id}`);
	$effect(() => {
		void what;
		untrack(load);
	});

	async function load() {
		page = null;
		error = '';
		editing = null;
		try {
			page = await getTasks(base, number);
		} catch (e) {
			error = errorText(e);
		}
	}

	function edit(task: HwTask) {
		editing = task.n;
		text = task.text;
		steps = (task.steps ?? []).join('\n');
		hints = (task.hints ?? []).join('\n');
	}

	/** The assistant could not reword this one: it stayed the class's. */
	const same = (a: HwTask, b: HwTask) =>
		JSON.stringify([a.text, a.steps ?? [], a.hints ?? []]) === JSON.stringify([b.text, b.steps ?? [], b.hints ?? []]);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (editing === null) return;
		busy = true;
		error = '';
		try {
			page = await correctTask(base, number, { n: editing, instruction: text, steps: steps.split('\n'), hints: hints.split('\n') });
			editing = null;
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

{#snippet shown(task: HwTask)}
	<p class="text">{task.text}</p>
	{#if task.steps?.length}<ol>{#each task.steps as s, i (i)}<li>{s}</li>{/each}</ol>{/if}
	{#if task.hints?.length}
		<small class="lbl">{t('versions.hints')}</small>
		<ul>{#each task.hints as h, i (i)}<li>{h}</li>{/each}</ul>
	{/if}
{/snippet}

<div class="preview">
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	{#if page}
		{#each page.tasks as task, i (task.n)}
			{@const key = keyText(task, page.key.find((k) => k.n === task.n))}
			<article>
				<div class="head">
					<h4>{t('homework.task', { n: task.n })}{#if same(task, page.class[i])}<small class="lbl">{' · '}{t('versions.sameTask')}</small>{/if}</h4>
					{#if !locked && editing === null}
						<button type="button" class="btn secondary" onclick={() => edit(task)}>{t('versions.correct')}</button>
					{/if}
				</div>
				<div class="pair">
					<div>
						<span class="lbl">{t('versions.previewPupil')}</span>
						{#if editing === task.n}
							<form onsubmit={save}>
								<label class="field"><span>{t('versions.taskText')}</span><textarea rows="5" maxlength="4000" bind:value={text}></textarea></label>
								<label class="field"><span>{t('versions.taskSteps')}</span><textarea rows="4" bind:value={steps}></textarea></label>
								<label class="field"><span>{t('versions.taskHints')}</span><textarea rows="2" bind:value={hints}></textarea></label>
								<div class="actions">
									<button type="submit" class="btn" disabled={busy || !text.trim()}>{t('homework.save')}</button>
									<button type="button" class="btn secondary" disabled={busy} onclick={() => (editing = null)}>{t('common.cancel')}</button>
								</div>
							</form>
						{:else}
							{@render shown(task)}
						{/if}
					</div>
					<div class="class">
						<span class="lbl">{t('versions.previewClass')}</span>
						{@render shown(page.class[i])}
					</div>
				</div>
				{#if task.options?.length}<p class="same"><span class="lbl">{t('versions.sameOptions')}</span> {task.options.join(' · ')}</p>{/if}
				{#if key}<p class="same"><span class="lbl">{t('homework.keyLabel')}:</span> {key}</p>{/if}
			</article>
		{/each}
	{:else if !error}
		<p class="muted">{t('common.loading')}</p>
	{/if}
</div>

<style>
	.preview { display: grid; gap: 0.75rem; min-width: 0; }
	.preview p, h4 { margin: 0; }
	article { display: grid; gap: 0.5rem; padding: 0.8rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); min-width: 0; }
	.head { display: flex; justify-content: space-between; align-items: center; gap: 0.5rem; }
	.pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(16rem, 100%), 1fr)); gap: 0.8rem; }
	.pair > div { display: grid; gap: 0.3rem; align-content: start; min-width: 0; }
	.class { padding-left: 0.8rem; border-left: 3px solid var(--border); }
	.text { white-space: pre-line; overflow-wrap: anywhere; }
	.lbl { font-size: 0.85rem; color: var(--muted); }
	ol, ul { margin: 0; padding-left: 1.3rem; }
	form { display: grid; gap: 0.4rem; }
	.same { font-size: 0.92rem; overflow-wrap: anywhere; white-space: pre-line; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
</style>
