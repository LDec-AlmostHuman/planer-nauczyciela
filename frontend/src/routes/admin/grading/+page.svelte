<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api.ts';
	import ScaleEditor from '#lib/components/grading/ScaleEditor.svelte';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { features, loadFeatures } from '#lib/features.svelte.ts';
	import type { Scale, ScaleInput } from '#lib/grading-types.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { session } from '#lib/session.svelte.ts';

	// Phase 12 (CR-02): the school's grading rules (WZO), set by the school admin only.
	// COMPLIANCE-REVIEW: CR-02 - no AI; templates are only a starting point until saved.
	const isAdmin = $derived(session.me?.user.role === 'school_admin');
	let draft = $state<ScaleInput>({ name: '', rounding: 'none', thresholds: [] });
	let templates = $state<ScaleInput[]>([]);
	let hasScale = $state(false);
	let loaded = $state(false);
	let locked = $state(false);
	let error = $state('');
	let saved = $state(false);
	let busy = $state(false);

	function fail(e: unknown) {
		if (e instanceof ApiError && e.status === 423) locked = true;
		else error = errorText(e);
	}

	onMount(async () => {
		await loadFeatures();
		if (!features.grading || !isAdmin) return;
		try {
			const [scale, tpls] = await Promise.all([
				api<Scale | null>('GET', '/api/grading/scale'),
				api<ScaleInput[]>('GET', '/api/grading/templates').catch(() => [] as ScaleInput[])
			]);
			templates = tpls ?? [];
			if (scale) {
				hasScale = true;
				draft = { name: scale.name, rounding: scale.rounding, thresholds: scale.thresholds.map((th) => ({ ...th })) };
			}
		} catch (e) {
			fail(e);
		} finally {
			loaded = true;
		}
	});

	async function save() {
		busy = true;
		error = '';
		saved = false;
		try {
			const body = $state.snapshot(draft);
			body.name = body.name.trim();
			body.thresholds = body.thresholds.map((th) => ({ from: Number(th.from), label: th.label.trim(), value: Number(th.value) }));
			await api<Scale>('PUT', '/api/grading/scale', body);
			hasScale = true;
			saved = true;
		} catch (e) {
			fail(e);
		} finally {
			busy = false;
		}
	}
</script>

<h1>{t('grading.adminTitle')}</h1>

{#if !features.loaded}
	<p class="muted">{t('common.loading')}</p>
{:else if !features.grading}
	<p class="notice">{t('common.featureDisabled')}</p>
{:else if !isAdmin}
	<p class="notice">{t('grading.adminOnly')}</p>
{:else if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={true} />
{:else if !loaded}
	<p class="muted">{t('common.loading')}</p>
{:else}
	<section class="card">
		<p class="lead">{t('grading.adminLead')}</p>
		{#if !hasScale}<p class="notice warn">{t('grading.noScaleYet')}</p>{/if}
		<ScaleEditor bind:draft {templates} readonly={STATIC_DEMO} {busy} onsave={save} />
		{#if saved}<p class="notice ok saved">{t('grading.scaleSaved')}</p>{/if}
		{#if error}<p class="notice error saved">{error}</p>{/if}
	</section>
{/if}

<style>
	.saved { margin: 0.9rem 0 0; }
</style>
