<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { needsNote } from '#lib/roster.ts';
	import type { RosterCounts } from '#lib/roster-types.ts';
	import type { ClassProfile } from '#lib/studio-types.ts';
	import type { ClassData } from '#lib/types.ts';

	/**
	 * Phase 12 (CR-01) "Uzupełnij profil klasy": shows the anonymous counts (never names) and, after
	 * the teacher confirms, writes the number of students and a needs note into the class profile.
	 * Lesson length and equipment are kept from the current profile (read fresh before saving).
	 */
	let {
		classId,
		onapplied,
		onclose,
		onfail
	}: {
		classId: string;
		onapplied: (p: ClassProfile) => void;
		onclose: () => void;
		onfail: (e: unknown) => void;
	} = $props();

	let counts = $state<RosterCounts | null>(null);
	let current = $state<ClassProfile | null>(null);
	let busy = $state(false);
	const note = $derived(counts ? needsNote(counts) : '');

	onMount(async () => {
		try {
			const [c, cls] = await Promise.all([
				api<RosterCounts>('GET', `/api/classes/${classId}/students/profile`),
				api<ClassData>('GET', `/api/classes/${classId}`)
			]);
			counts = c;
			current = cls.studio_profile ?? null;
		} catch (e) {
			onfail(e);
			onclose();
		}
	});

	async function apply() {
		if (!counts) return;
		busy = true;
		try {
			const body: ClassProfile = {
				students_count: counts.students_count || null,
				lesson_minutes: current?.lesson_minutes ?? null,
				equipment: current?.equipment ?? [],
				needs_note: note || null
			};
			const saved = await api<ClassProfile | null>('PUT', `/api/classes/${classId}/profile`, body);
			onapplied(saved && typeof saved === 'object' && 'equipment' in saved ? saved : body);
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}
</script>

<div class="profile">
	<h3>{t('roster.profileTitle')}</h3>
	<p class="muted">{t('roster.profileLead')}</p>
	{#if !counts}
		<p class="muted">{t('common.loading')}</p>
	{:else}
		<p>{t('roster.profileCount', { n: counts.students_count })}</p>
		<p class="label">{t('roster.profileNote')}</p>
		<p class="code note">{note || t('roster.profileNoNeeds')}</p>
		{#if current?.needs_note && current.needs_note !== note}
			<p class="muted">{t('roster.profileReplaces', { note: current.needs_note })}</p>
		{/if}
		<p class="muted">{t('roster.profileKeeps')}</p>
		<div class="actions">
			{#if !STATIC_DEMO}
				<button type="button" class="btn" onclick={apply} disabled={busy}>{t('roster.profileApply')}</button>
			{/if}
			<button type="button" class="btn secondary" onclick={onclose} disabled={busy}>{t('common.cancel')}</button>
		</div>
	{/if}
</div>

<style>
	.profile { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem; margin: 0.75rem 0; }
	h3 { margin: 0 0 0.4rem; font-size: 1rem; }
	.label { margin: 0 0 0.3rem; }
	.note { display: block; overflow-wrap: anywhere; }
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; }
</style>
