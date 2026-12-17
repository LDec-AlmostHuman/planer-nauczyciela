<script lang="ts">
	import { to } from '#lib/paths.ts';
	import { goto } from '$app/navigation';
	import { api } from '#lib/api.ts';
	import { cat, yearLabel } from '#lib/catalog.ts';
	import { nextSchoolYear } from '#lib/class-year.ts';
	import { newTextMove, roman } from '#lib/classes.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { ClassData, Reference } from '#lib/types.ts';

	/** Phase 24 D (Phase 20 revision 2, item 15): "Przenieś na nowy rok szkolny" - what the new
	 * class gets and what stays behind, then the copy; the teacher lands on the new class. The
	 * class page's button opens it (`open`). */
	let { data, open = $bindable(), onfail }: { data: ClassData; open: boolean; onfail: (e: unknown) => void } = $props();

	let busy = $state(false);
	const year = $derived(yearLabel(nextSchoolYear(data.school_year) ?? ''));
	// Phase 25 stage 4d: a primary class whose copy follows the new text is told before the move.
	let reference = $state<Reference | null>(null);
	$effect(() => {
		if (open && !reference) {
			api<Reference>('GET', '/api/reference').then((r) => (reference = r), onfail);
		}
	});
	const crossing = $derived(newTextMove(reference, data, nextSchoolYear(data.school_year) ?? ''));

	async function move() {
		busy = true;
		try {
			const c = await api<ClassData>('POST', `/api/classes/${data.id}/next-year`);
			open = false;
			await goto(to(`/classes/${c.id}`));
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if open}
	<div class="notice move">
		<p><strong>{t('classes.nextYearTitle', { name: data.name, year })}</strong></p>
		<p>{t('classes.nextYearCopies', { year })}</p>
		<p>{t('classes.nextYearLeaves')}</p>
		{#if crossing}
			<p class="crossing">{t('classes.nextYearNewText', { year, grade: roman(data.grade) })}</p>
			{#if crossing.edb}<p>{t('classes.nextYearEdb')}</p>{/if}
			{#if crossing.level && data.variant}
				<p>{t('classes.nextYearLevel', { from: cat('var', data.variant), to: cat('var', crossing.level) })}</p>
			{/if}
		{/if}
		<p class="muted">{t('classes.nextYearOld')}</p>
		<div class="actions">
			<button type="button" class="btn" onclick={move} disabled={busy}>{t('classes.nextYearGo', { year })}</button>
			<button type="button" class="btn secondary" onclick={() => (open = false)} disabled={busy}>{t('common.cancel')}</button>
		</div>
	</div>
{/if}

<style>
	.move { margin-top: 1rem; }
	.move p { margin: 0 0 0.6rem; }
	.crossing { font-weight: 600; }
</style>
