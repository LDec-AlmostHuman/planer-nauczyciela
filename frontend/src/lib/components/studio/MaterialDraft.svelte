<script lang="ts">
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Check, Material } from '#lib/studio-types.ts';
	import CheckList from './checks/CheckList.svelte';

	/**
	 * Phase 21 (the user: approve / modify / regenerate "until 'generate the final documents'";
	 * errors must show during the session): the material's state - draft or approved -,
	 * "Zatwierdź", "Popraw" with a note (the next version from the current one), a file that
	 * could not be built after the last change, and the material's own checks, shown as soon as
	 * it is generated.
	 */
	let {
		material,
		checks,
		materials,
		disabled,
		run
	}: {
		material: Material;
		/** The checks of this material. */
		checks: Check[];
		materials: Material[];
		disabled: boolean;
		run: (method: string, path: string, body?: unknown) => Promise<boolean>;
	} = $props();

	let improving = $state(false);
	let note = $state('');
	const errors = $derived(checks.filter((c) => c.level === 'error'));
	const warnings = $derived(checks.filter((c) => c.level === 'warning'));
	const base = $derived(`/materials/${material.kind}`);

	function approve() {
		const asking = !material.approved && errors.length;
		if (asking && !confirm(t('studio.confirmApproveErrors', { n: errors.length }))) return;
		run('PUT', `${base}/approved`, { approved: !material.approved });
	}

	// Phase 22 (B7): "Popraw" writes a new version - with a paid key, after the tick.
	const cost = new CostGate();

	async function improve(e: SubmitEvent) {
		e.preventDefault();
		if (!cost.ok) return;
		if (await cost.go(() => run('POST', `${base}/regenerate`, { note: note.trim() }))) {
			improving = false;
			note = '';
		}
	}
</script>

<div class="draft">
	<div class="row">
		<span class="badge" class:ok={material.approved}>
			{material.approved ? t('studio.approvedBadge') : t('studio.draftBadge')}
		</span>
		<button
			type="button"
			class={material.approved ? 'btn secondary' : 'btn'}
			onclick={approve}
			disabled={disabled || (!material.approved && !!material.doc_error)}
		>
			{material.approved ? t('studio.unapprove') : t('studio.approve')}
		</button>
		{#if !material.locked}
			<button type="button" class="btn secondary" onclick={() => (improving = !improving)} {disabled} aria-expanded={improving}>
				{t('studio.improve')}
			</button>
		{/if}
		{#if !material.approved}<span class="muted hint">{t('studio.approveHint')}</span>{/if}
	</div>
	{#if improving}
		<form class="improve" onsubmit={improve}>
			<label for="improve-{material.kind}">{t('studio.improveLabel')}</label>
			<textarea
				id="improve-{material.kind}"
				rows="3"
				maxlength="1000"
				placeholder={t('studio.improvePlaceholder')}
				bind:value={note}
			></textarea>
			<small class="muted">{t('studio.improveHint')}</small>
			<div class="row">
				<CostConfirm gate={cost} {disabled} />
				<button type="submit" class="btn" disabled={disabled || !note.trim() || !cost.ok}>{t('studio.improveSend')}</button>
				<button type="button" class="btn secondary" onclick={() => (improving = false)}>{t('common.cancel')}</button>
			</div>
		</form>
	{/if}
	{#if material.doc_error}
		<div class="notice error">
			<p>{t('studio.docError', { file: material.doc_error.file })}</p>
			<details>
				<summary>{t('studio.docErrorDetail')}</summary>
				<code>{material.doc_error.detail}</code>
			</details>
		</div>
	{/if}
	<CheckList title={t('studio.materialErrors')} checks={errors} {materials} />
	<CheckList title={t('studio.materialWarnings')} checks={warnings} {materials} />
</div>

<style>
	.draft { display: grid; gap: 0.5rem; margin: 0 0 0.75rem; }
	.row { display: flex; flex-wrap: wrap; gap: 0.5rem 0.75rem; align-items: center; }
	.row .btn { padding: 0.3rem 0.8rem; font-size: 0.9rem; }
	.badge.ok { background: var(--accent-soft); border-color: var(--accent); }
	.hint { font-size: 0.85rem; }
	.improve { display: grid; gap: 0.35rem; }
	.improve label { font-weight: 600; }
	textarea { width: 100%; box-sizing: border-box; }
	.notice { margin: 0; }
	.notice p { margin: 0 0 0.25rem; }
	code { display: block; white-space: pre-wrap; overflow-wrap: anywhere; font-size: 0.8rem; }
</style>
