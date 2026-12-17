<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { homeworkStatus, type HomeworkItem, type HomeworkList } from '#lib/homework.ts';
	import { fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import NewHomework from './NewHomework.svelte';

	/**
	 * Phase 23 Stage 2, step H3: the class page's card "Prace domowe i sprawdziany" - the class's
	 * homework with where each stands and how many pupils handed it in, and "Nowa praca" (from a
	 * ready pack or a loaded exam). A new one opens in its editor. The class's own teacher only.
	 */
	let { classId }: { classId: string } = $props();

	let data = $state<HomeworkList | null>(null);
	let adding = $state(false);
	let error = $state('');
	const now = new Date();

	function statusText(h: HomeworkItem): string {
		const s = homeworkStatus(h, now);
		const date = s === 'waiting' ? h.opens_at : h.closes_at;
		return t(`homework.status_${s}` as TKey, { date: date ? fmtStamp(date) : '' });
	}

	const editor = (id: string) => to(`/classes/${classId}/homework/${id}`);

	onMount(async () => {
		try {
			data = await api<HomeworkList>('GET', `/api/classes/${classId}/homework`);
		} catch (e) {
			error = errorText(e);
		}
	});
</script>

<section class="card homework" aria-labelledby="homework-title">
	<h2 id="homework-title">{t('homework.cardTitle')}</h2>
	<p class="muted">{t('homework.cardLead')}</p>
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
	{#if data}
		{#if !data.seats}<p class="notice warn">{t('homework.noSeats')}</p>{/if}
		{#if data.items.length}
			<ul>
				{#each data.items as h (h.id)}
					{@const s = homeworkStatus(h, now)}
					<li>
						<a href={editor(h.id)}>
							<strong>{h.title}</strong>
							<small class="muted">
								{t(`homework.kind_${h.source}` as TKey)} · <span class="state {s}">{statusText(h)}</span>{s !== 'draft'
									? ` · ${t('homework.progress', { done: h.submitted, all: data.seats })}`
									: ''}
							</small>
						</a>
					</li>
				{/each}
			</ul>
		{:else}
			<p class="muted">{t('homework.empty')}</p>
		{/if}
		{#if adding}
			<NewHomework {classId} oncreated={(h) => goto(editor(h.id))} />
		{:else}
			<div><button type="button" class="btn" onclick={() => (adding = true)}>{t('homework.newTitle')}</button></div>
		{/if}
	{/if}
</section>

<style>
	.homework { display: grid; gap: 0.75rem; }
	.homework h2, .homework p { margin: 0; }
	ul { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.5rem; }
	li a { display: grid; gap: 0.2rem; padding: 0.7rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); color: inherit; text-decoration: none; }
	li a:hover, li a:focus-visible { border-color: var(--accent); background: var(--accent-soft); }
	li strong { overflow-wrap: anywhere; }
	.state.open { color: var(--accent); font-weight: 600; }
</style>
