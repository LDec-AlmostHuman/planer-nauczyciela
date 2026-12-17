<script lang="ts">
	import { subjectOf } from '#lib/catalog.ts';
	import { fmtStamp, t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { label } from '#lib/studio.ts';
	import type { ClassGroup, HomeDesign } from '#lib/studio-home.ts';

	/**
	 * One class on the studio home (Phase 16, the pilot teacher): its latest topic on the first page, all
	 * topics on click, older lessons in the archive. `canCreate`: show "Nowa lekcja" for the class.
	 */
	let { group, canCreate }: { group: ClassGroup; canCreate: boolean } = $props();
	let open = $state(false);
	const count = $derived(group.recent.length + group.archive.length);
</script>

{#snippet row(d: HomeDesign)}
	<li>
		<a href={to(`/studio/${d.id}`)}>{d.topic}</a>
		<span class="meta"><span class="badge">{label('status', d.status)}</span><span class="muted">{fmtStamp(d.updated_at)}</span></span>
	</li>
{/snippet}

<article class="card">
	<header>
		<h2>
			{group.classId ? group.name : t('studio.homeQuick')}
			{#if group.subject}<span class="muted">{subjectOf(group)}</span>{/if}
		</h2>
		{#if canCreate && group.classId}
			<a class="btn secondary" href={to(`/studio/new?class=${group.classId}`)}>{t('studio.homeNewForClass')}</a>
		{/if}
	</header>
	{#if group.latest}
		<p class="latest">
			<span class="muted">{t('studio.homeLatest')}:</span>
			<a href={to(`/studio/${group.latest.id}`)}>{group.latest.topic}</a>
		</p>
		{#if count > 1}
			<button type="button" class="btn secondary" aria-expanded={open} onclick={() => (open = !open)}>
				{t('studio.homeTopics', { n: count })}
			</button>
		{/if}
		{#if open}
			<ul class="list">
				{#each group.recent as d (d.id)}{@render row(d)}{/each}
			</ul>
			{#if group.archive.length}
				<details>
					<summary>{t('studio.homeArchive', { n: group.archive.length })}</summary>
					<ul class="list">
						{#each group.archive as d (d.id)}{@render row(d)}{/each}
					</ul>
				</details>
			{/if}
		{/if}
	{:else}
		<p class="muted">{t('studio.homeNone')}</p>
	{/if}
</article>

<style>
	header { display: flex; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; flex-wrap: wrap; }
	h2 { margin: 0; font-size: 1.15rem; display: flex; gap: 0.6rem; align-items: baseline; flex-wrap: wrap; }
	h2 .muted { font-size: 0.95rem; font-weight: 400; }
	.latest { margin: 0.6rem 0 0.3rem; overflow-wrap: anywhere; }
	li { display: flex; gap: 0.3rem 1rem; justify-content: space-between; flex-wrap: wrap; overflow-wrap: anywhere; }
	.meta { display: flex; gap: 0.6rem; align-items: center; }
	details { margin-top: 0.5rem; }
	summary { cursor: pointer; color: var(--muted); }
</style>
