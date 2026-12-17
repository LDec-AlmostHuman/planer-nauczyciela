<script lang="ts">
	import { fmtDate, fmtStamp, t } from '#lib/i18n/translations.ts';
	import VersionsLink from '#lib/components/versions/VersionsLink.svelte';
	import { to } from '#lib/paths.ts';
	import type { SharedLessonView } from '#lib/pupil-class-types.ts';
	import SharedUpdate from './SharedUpdate.svelte';

	/**
	 * Phase 23 Stage 1: the lessons shared with the class - since when, how many times pupils
	 * opened each (a count only), "Zaktualizuj" when the pack changed after sharing, "Zobacz u
	 * ucznia" (a preview, not counted) and "Cofnij udostępnienie".
	 */
	let {
		lessons,
		code,
		owner,
		busy,
		onshare
	}: {
		lessons: SharedLessonView[];
		/** The class's code while it lets pupils in. */
		code: string | null;
		owner: boolean;
		busy: boolean;
		onshare: (designId: string, method: 'POST' | 'DELETE', versions?: boolean) => void;
	} = $props();

	const opens = (n: number) =>
		n === 0 ? t('pupils.opensNone') : n === 1 ? t('pupils.opensOne') : t('pupils.opensMany', { n });
</script>

<div class="shared">
	<h3>{t('pupils.sharedTitle')}</h3>
	{#if lessons.length}
		<ul>
			{#each lessons as l (l.design_id)}
				<li>
					<p class="topic">
						{#if l.seq}<span class="muted">{t('pupils.lessonSeq', { n: l.seq })}{l.date ? ` (${fmtDate(l.date)})` : ''}:</span>{/if}
						<strong>{l.topic}</strong>
					</p>
					<p class="muted">{t('pupils.sharedAt', { date: fmtStamp(l.shared_at) })} · {opens(l.opens)}</p>
					{#if l.changed}<p class="notice warn">{t('pupils.changed')}</p>{/if}
					{#if owner && l.changed}
						<SharedUpdate pupils={l.versions?.pupils ?? 0} {busy} onupdate={(versions) => onshare(l.design_id, 'POST', versions)} />
					{:else if owner && l.versions}
						<VersionsLink counts={l.versions} design={l.design_id} />
					{/if}
					<div class="actions">
						{#if code}
							<a class="btn secondary" href={to(`/klasa/${code}/${l.design_id}?podglad`)} target="_blank" rel="noopener">{t('pupils.view')}</a>
						{/if}
						{#if owner}
							<a class="btn secondary" href={to(`/studio/${l.design_id}`)}>{t('pupils.studio')}</a>
							<button
								type="button"
								class="btn secondary"
								disabled={busy}
								onclick={() => confirm(t('pupils.unshareConfirm')) && onshare(l.design_id, 'DELETE')}>{t('pupils.unshare')}</button
							>
						{/if}
					</div>
				</li>
			{/each}
		</ul>
	{:else}
		<p class="muted">{t('pupils.sharedEmpty')}</p>
	{/if}
</div>

<style>
	.shared { display: grid; gap: 0.6rem; padding-top: 0.75rem; border-top: 1px solid var(--border); }
	h3 { margin: 0; font-size: 1rem; }
	p { margin: 0; }
	ul { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.6rem; }
	li { display: grid; gap: 0.35rem; padding: 0.75rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); }
	.topic { overflow-wrap: anywhere; }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
</style>
