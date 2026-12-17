<script lang="ts">
	import { curriculumStore } from '#lib/curriculum.svelte.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { REQ_STAGES, type CurriculumRequirement, type Req } from '#lib/types.ts';
	import ReqOptional from './ReqOptional.svelte';
	import ReqPicker from './ReqPicker.svelte';

	/**
	 * Phase 10: requirement tags of a lesson (at most 6). With a podstawa document loaded, tags are
	 * picked from it (code and official text, text not editable); free-text tags have no code.
	 */
	let { reqs = $bindable(), fid }: { reqs: Req[]; fid: string } = $props();

	const MAX = 6;
	const doc = $derived(curriculumStore.doc);
	const full = $derived(reqs.length >= MAX);
	const taken = $derived(reqs.map((r) => r.code).filter((c): c is string => !!c));

	// Phase 25 B2: whether the act leaves a tagged requirement to the teacher (from the loaded podstawa).
	const optionalOf = (code: string) => doc?.requirements.find((x) => x.code === code)?.optional;

	function pick(r: CurriculumRequirement) {
		if (!full) reqs = [...reqs, { code: r.code, text: r.text, stage: 'introduce' }];
	}

	function addFree() {
		if (!full) reqs = [...reqs, { code: null, text: '', stage: 'introduce' }];
	}

	function remove(i: number) {
		reqs = reqs.filter((_, j) => j !== i);
	}
</script>

<fieldset>
	<legend>{t('plan.reqTitle')}</legend>
	<p class="muted">{doc ? t('plan.reqLeadDoc', { title: doc.title }) : t('plan.reqLeadFree')}</p>
	{#each reqs as r, i (i)}
		<div class="req">
			<div class="field text">
				{#if r.code}
					<p class="muted">{t('plan.reqText')} <span class="code">{r.code}</span> <ReqOptional optional={optionalOf(r.code)} /></p>
					<p>{r.text}</p>
				{:else}
					<label for="{fid}-req-{i}">{t('plan.reqText')}</label>
					<input id="{fid}-req-{i}" bind:value={r.text} maxlength="300" />
				{/if}
			</div>
			<div class="field">
				<label for="{fid}-stage-{i}">{t('plan.reqStage')}</label>
				<select id="{fid}-stage-{i}" bind:value={r.stage}>
					{#each REQ_STAGES as s (s)}
						<option value={s}>{t(`plan.stage_${s}` as TKey)}</option>
					{/each}
				</select>
			</div>
			<button type="button" class="btn secondary" onclick={() => remove(i)}>{t('plan.reqRemove')}</button>
		</div>
	{/each}
	{#if full}
		<p class="muted">{t('plan.reqMax')}</p>
	{/if}
	{#if doc}
		<ReqPicker {doc} {taken} disabled={full} onpick={pick} {fid} />
	{/if}
	<button type="button" class="btn secondary" onclick={addFree} disabled={full}>{t('plan.reqAdd')}</button>
</fieldset>

<style>
	fieldset { border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem 1rem; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0 0.3rem; }
	.req { display: flex; flex-wrap: wrap; gap: 0 0.75rem; align-items: flex-end; border-bottom: 1px solid var(--border); margin-bottom: 0.6rem; }
	.req .text { flex: 1 1 16rem; min-width: 0; }
	.req .text p { margin: 0; overflow-wrap: anywhere; }
	.req .btn { margin-bottom: 0.9rem; padding: 0.3rem 0.75rem; }
	.code { font-size: 0.8rem; }
</style>
