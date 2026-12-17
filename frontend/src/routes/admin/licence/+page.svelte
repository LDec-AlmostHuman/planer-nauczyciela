<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { fmtDate, t, type TKey } from '#lib/i18n/translations.ts';
	import { loadMe } from '#lib/session.svelte.ts';
	import type { LicenceSummary, LicenceView } from '#lib/types.ts';

	type Resp = { status: LicenceView; licences: LicenceSummary[] };

	let data = $state<Resp | null>(null);
	let code = $state('');
	let error = $state('');
	let ok = $state('');
	let busy = $state(false);

	const STATE: Record<LicenceView['state'], TKey> = {
		not_installed: 'licence.stateNone',
		active: 'licence.stateActive',
		warning: 'licence.stateWarning',
		final_warning: 'licence.stateFinal',
		locked: 'licence.stateLocked'
	};

	onMount(async () => {
		try {
			data = await api<Resp>('GET', '/api/licence');
		} catch (e) {
			error = errorText(e);
		}
	});

	async function install(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		ok = '';
		try {
			data = await api<Resp>('POST', '/api/licence', { code });
			code = '';
			ok = t('licence.installed');
			await loadMe();
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

<h1>{t('licence.title')}</h1>

{#if data}
	<section class="card">
		<h2>{t(STATE[data.status.state])}</h2>
		{#if data.status.covered_until}
			<p>{t('licence.coveredUntil', { date: fmtDate(data.status.covered_until) })}</p>
			<p class="muted">{t('licence.daysLeft', { days: data.status.days_left ?? 0 })}</p>
		{/if}
		{#if data.status.next_starts}
			<p>{t('licence.nextStarts', { date: fmtDate(data.status.next_starts) })}</p>
		{/if}
		{#if data.status.clock_tampered}
			<div class="notice error">{t('licence.clockTampered')}</div>
		{/if}
	</section>
{/if}

<section class="card">
	<h2>{t('licence.installTitle')}</h2>
	<p class="lead">{t('licence.installLead')}</p>
	<form onsubmit={install}>
		<div class="field">
			<label for="code">{t('licence.codeLabel')}</label>
			<textarea id="code" class="mono" bind:value={code} required></textarea>
		</div>
		{#if error}<div class="notice error">{error}</div>{/if}
		{#if ok}<div class="notice ok">{ok}</div>{/if}
		<button class="btn" disabled={busy}>{t('licence.installButton')}</button>
	</form>
</section>

{#if data && data.licences.length > 0}
	<section class="card">
		<h2>{t('licence.listTitle')}</h2>
		<ul class="list">
			{#each data.licences as l (l.id)}
				<li>
					<span>{t(l.kind === 'summer' ? 'licence.kindSummer' : 'licence.kindSchoolYear')}</span>
					<span>{t('licence.period', { from: fmtDate(l.valid_from), to: fmtDate(l.valid_to) })}</span>
					<!-- Phase 24 E: an individual teacher's licence counts every account. -->
					{#if l.holder === 'teacher'}
						<span class="muted">{t('licence.holderTeacher')} - {t('licence.usersLimit', { n: l.max_teachers })}</span>
					{:else}
						<span class="muted">
							{l.max_teachers === 0 ? t('licence.teachersUnlimited') : t('licence.teachersLimit', { n: l.max_teachers })}
						</span>
					{/if}
				</li>
			{/each}
		</ul>
	</section>
{/if}

<section class="card">
	<h2>{t('licence.exportTitle')}</h2>
	<p class="lead">{t('licence.exportLead')}</p>
	<a class="btn secondary" href="/api/admin/export" download>{t('licence.exportButton')}</a>
</section>
