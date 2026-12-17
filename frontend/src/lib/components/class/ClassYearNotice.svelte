<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { api } from '#lib/api.ts';
	import { yearLabel } from '#lib/catalog.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { ClassData } from '#lib/types.ts';

	/** Phase 24 D (Phase 20 revision 2, item 15): on a class moved to the next school year, the
	 * notice about its new version with "Archiwizuj" / "Usuń" / "Zostaw" (the user: the old class
	 * stays editable, the notice suggests archiving or removing it); on an archived class, the way
	 * back. Only the class's teacher gets the buttons. */
	let {
		data,
		owner,
		onchange,
		onremove,
		onfail
	}: {
		data: ClassData;
		owner: boolean;
		onchange: (c: ClassData) => void;
		onremove: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	let busy = $state(false);

	async function call(method: string, path: string, body?: unknown) {
		busy = true;
		try {
			onchange(await api<ClassData>(method, `/api/classes/${data.id}${path}`, body));
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if data.archived}
	<div class="notice year">
		<p>{t('classes.archivedNotice')}</p>
		{#if owner}
			<div class="actions">
				<button type="button" class="btn secondary" disabled={busy} onclick={() => call('PUT', '/archived', { archived: false })}>
					{t('classes.unarchive')}
				</button>
			</div>
		{/if}
	</div>
{:else if data.next_year?.notice}
	{@const year = yearLabel(data.next_year.school_year)}
	<div class="notice ok year">
		<p>{t('classes.nextYearNotice', { year })}</p>
		<div class="actions">
			<a class="btn" href={to(`/classes/${data.next_year.id}`)}>{t('classes.nextYearOpen', { year })}</a>
			{#if owner}
				<button type="button" class="btn secondary" disabled={busy} onclick={() => call('PUT', '/archived', { archived: true })}>
					{t('classes.archive')}
				</button>
				<button type="button" class="btn secondary" disabled={busy} onclick={onremove}>{t('classes.delete')}</button>
				<button type="button" class="btn secondary" disabled={busy} onclick={() => call('POST', '/next-year/keep')}>
					{t('classes.keep')}
				</button>
			{/if}
		</div>
	</div>
{/if}

<style>
	.year { margin-bottom: 1rem; }
	.year p { margin: 0 0 0.6rem; }
</style>
