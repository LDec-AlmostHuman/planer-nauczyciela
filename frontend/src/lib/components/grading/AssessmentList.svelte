<script lang="ts">
	import { fmtNum, gLabel } from '#lib/grading.ts';
	import type { Assessment } from '#lib/grading-types.ts';
	import { fmtDate, t } from '#lib/i18n/translations.ts';

	/** Assessments of the class, newest first, with "Wpisz oceny", edit and delete (not in the demo). */
	let {
		assessments,
		openId,
		readonly,
		busy,
		onopen,
		onedit,
		ondelete
	}: {
		assessments: Assessment[];
		openId: string | null;
		readonly: boolean;
		busy: boolean;
		onopen: (a: Assessment) => void;
		onedit: (a: Assessment) => void;
		ondelete: (a: Assessment) => void;
	} = $props();

	const sorted = $derived([...assessments].sort((a, b) => b.date.localeCompare(a.date)));
</script>

{#if !assessments.length}
	<p class="muted">{t('grading.empty')}</p>
{:else}
	<ul class="list">
		{#each sorted as a (a.id)}
			<li class={a.id === openId ? 'open' : ''}>
				<div class="info">
					<strong>{a.title}</strong>
					<span class="muted">{fmtDate(a.date)} · {gLabel('cat', a.category)} · {gLabel('kind', a.kind)}</span>
					<span class="badges">
						<span class="badge">{gLabel('area', a.area)}</span>
						<span class="badge">{t('grading.weightN', { n: a.weight })}</span>
						{#if a.kind === 'points' && a.max_points != null}
							<span class="badge">{t('grading.maxPointsN', { n: fmtNum(a.max_points) })}</span>
						{:else if a.kind === 'criterion'}
							<span class="badge">{t('grading.levelsN', { n: a.levels?.length ?? 0 })}</span>
						{/if}
						{#if a.design_id}<span class="badge">{t('grading.fromQuiz')}</span>{/if}
					</span>
				</div>
				<div class="actions">
					<button type="button" class={a.id === openId ? 'btn' : 'btn secondary'} onclick={() => onopen(a)}>
						{t('grading.enter')}
					</button>
					{#if !readonly}
						<button type="button" class="btn secondary" onclick={() => onedit(a)} disabled={busy}>{t('grading.edit')}</button>
						<button type="button" class="btn secondary" onclick={() => ondelete(a)} disabled={busy}>{t('grading.delete')}</button>
					{/if}
				</div>
			</li>
		{/each}
	</ul>
{/if}

<style>
	.list li { align-items: center; }
	.info { display: grid; gap: 0.2rem; min-width: 0; overflow-wrap: anywhere; }
	.badges { display: flex; flex-wrap: wrap; gap: 0.3rem; }
	.actions { display: flex; flex-wrap: wrap; gap: 0.4rem; }
	.actions .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
</style>
