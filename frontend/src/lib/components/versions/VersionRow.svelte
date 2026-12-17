<script lang="ts">
	import type { Snippet } from 'svelte';
	import LiveProgress from '#lib/components/LiveProgress.svelte';
	import { jobErrorText } from '#lib/errors.ts';
	import { fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import { rowState, type PupilVersion } from '#lib/versions.ts';

	/**
	 * Phase 23 Stage 3, step A3: one register number of "Wersje dla uczniów" - what helps the pupil,
	 * how their version stands, and what the teacher can do with it. `canMake`: new versions may be
	 * made and, on a paid key, the cost is ticked. `preview` shows the version (a lesson's materials
	 * or a homework's tasks).
	 */
	let {
		pupil,
		busy,
		canMake,
		preview,
		onapprove,
		onprepare
	}: {
		pupil: PupilVersion;
		busy: boolean;
		canMake: boolean;
		preview: Snippet<[PupilVersion]>;
		onapprove: (number: number, approved: boolean) => void;
		onprepare: (number: number) => void;
	} = $props();

	let open = $state(false);
	const v = $derived(pupil.version);
	const at = $derived(rowState(v));
	const made = $derived(at === 'ready' || at === 'approved');
	const needs = $derived(pupil.needs.map((n) => t(`adaptation.need_${n}` as TKey)).join(' · '));
</script>

<li>
	<div class="row">
		<strong class="number">{t('homework.numberLabel', { n: pupil.number })}</strong>
		<div class="what">
			{#if needs}<span>{needs}</span>{/if}
			{#if pupil.note}<span class="muted">{t('versions.noteLabel', { note: pupil.note })}</span>{/if}
			<span class="state {at}">
				{at === 'approved' ? t('versions.status_approved', { date: fmtStamp(v?.approved_at ?? '') }) : t(`versions.status_${at}` as TKey)}
			</span>
			{#if v && (at === 'running' || at === 'queued') && v.kinds.length && v.kinds[0] !== 'homework'}
				<small class="muted">{t('versions.made', { list: v.kinds.map((k) => t(`versions.kind_${k}` as TKey)).join(', ') })}</small>
			{/if}
			{#if v && at === 'running'}<LiveProgress id={v.id} />{/if}
			{#if v && at === 'failed'}<small class="bad">{jobErrorText(v.error, true)}</small>{/if}
			{#if v && at === 'paste' && v.chat_error}<small class="bad">{t('versions.chatRefused', { reason: v.chat_error })}</small>{/if}
			{#if pupil.started}<small class="muted">{t('versions.started')}</small>
			{:else if v?.outdated}<small class="bad">{t('versions.outdated')}</small>{/if}
		</div>
		<div class="actions">
			{#if made}
				<button type="button" class="btn secondary" aria-expanded={open} onclick={() => (open = !open)}>{t(open ? 'versions.hide' : 'versions.show')}</button>
			{/if}
			{#if pupil.started}
				<!-- The tasks they got stay: nothing to approve or make again. -->
			{:else if at === 'ready'}
				<button type="button" class="btn" disabled={busy} onclick={() => onapprove(pupil.number, true)}>{t('versions.approve')}</button>
			{:else if at === 'approved'}
				<button type="button" class="btn secondary" disabled={busy} onclick={() => onapprove(pupil.number, false)}>{t('versions.withdraw')}</button>
			{/if}
			{#if !pupil.started && (made || at === 'failed' || at === 'none')}
				<button type="button" class="btn secondary" disabled={busy || !canMake} onclick={() => onprepare(pupil.number)}>
					{t(at === 'none' ? 'versions.prepare' : 'versions.again')}
				</button>
			{/if}
		</div>
	</div>
	{#if open && made}{@render preview(pupil)}{/if}
</li>

<style>
	li { display: grid; gap: 0.75rem; padding: 0.75rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); min-width: 0; }
	.row { display: flex; gap: 0.6rem 1rem; flex-wrap: wrap; align-items: flex-start; }
	.number { min-width: 3.5rem; }
	.what { display: grid; gap: 0.25rem; flex: 1 1 16rem; min-width: 0; overflow-wrap: anywhere; justify-items: start; }
	.state { font-size: 0.85rem; font-weight: 600; padding: 0.1rem 0.6rem; border-radius: 999px; border: 1px solid var(--border); }
	.state.ready { background: var(--warn-bg); border-color: var(--warn-border); }
	.state.approved { background: var(--accent-soft); border-color: var(--accent); color: var(--accent); }
	.bad { color: var(--danger, #b42318); }
	.actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
</style>
