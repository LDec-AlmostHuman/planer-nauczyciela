<script lang="ts">
	import { api } from '#lib/api.ts';
	import AiDraft from '#lib/components/ai/AiDraft.svelte';
	import { errorText } from '#lib/errors.ts';
	import { fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import type { PupilReport, Suggestion } from '#lib/report.ts';

	/**
	 * Step A4 (the user, 2026-12-12: "the assistant suggests profile changes; the teacher
	 * approves"): "Jak się uczy" - the assistant's few sentences, made on request, and its
	 * suggestions; a need changes only with "Dodaj do potrzeb" / "Usuń z potrzeb".
	 */
	let { report, url, onreport }: { report: PupilReport; url: string; onreport: (r: PupilReport) => void } = $props();

	let busy = $state(false);
	let error = $state('');

	const labels = $derived({
		make: t('report.make'),
		again: t('report.again'),
		working: t('report.working'),
		load: t('report.load'),
		privacy: t('report.aiPrivacy')
	});

	const needName = (s: Suggestion) => t(`adaptation.need_${s.need}` as TKey);

	function answerOf(s: Suggestion): string {
		return s.state === 'accepted' ? t(`report.accepted_${s.change}` as TKey) : t('report.dismissed');
	}

	async function answer(s: Suggestion, accept: boolean) {
		busy = true;
		error = '';
		try {
			onreport(await api<PupilReport>('POST', `${url}/suggestions`, { need: s.need, accept }));
		} catch (e) {
			error = errorText(e);
		} finally {
			busy = false;
		}
	}
</script>

<section class="card summary" class:empty={!report.summary} aria-labelledby="summary-title">
	<h2 id="summary-title">{t('report.summaryTitle')}</h2>
	{#if report.summary}
		<p class="text">{report.summary.summary}</p>
		<small class="muted">{t('report.summaryMade', { date: fmtStamp(report.summary.made_at) })}</small>
		{#if report.summary.suggestions.length}
			<div class="suggestions">
				<h3>{t('report.suggestions')}</h3>
				<ul>
					{#each report.summary.suggestions as s (s.need)}
						<li>
							<div>
								<strong>{t(`report.suggest_${s.change}` as TKey, { need: needName(s) })}</strong>
								<p>{s.reason}</p>
							</div>
							{#if s.state === 'open'}
								<span class="row">
									<button type="button" class="btn" disabled={busy} onclick={() => answer(s, true)}>{t(`report.accept_${s.change}` as TKey)}</button>
									<button type="button" class="btn secondary" disabled={busy} onclick={() => answer(s, false)}>{t('report.dismiss')}</button>
								</span>
							{:else}
								<span class="badge">{answerOf(s)}</span>
							{/if}
						</li>
					{/each}
				</ul>
			</div>
		{/if}
	{:else}
		<p class="muted">{report.enough ? t('report.summaryNone') : t('report.noData')}</p>
	{/if}
	{#if report.enough}
		<div class="make">
			<AiDraft {url} chat={report.chat} again={!!report.summary} disabled={busy} {labels} ondraft={onreport} />
		</div>
	{/if}
	{#if error}<p class="notice error" role="alert">{error}</p>{/if}
</section>

<style>
	.summary { display: grid; gap: 0.7rem; }
	.summary h2, .summary h3, .summary p { margin: 0; }
	.text { font-size: 1.05rem; max-width: 46rem; }
	.suggestions { display: grid; gap: 0.5rem; }
	.suggestions h3 { font-size: 1rem; }
	ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.6rem; }
	li { display: flex; justify-content: space-between; align-items: center; gap: 0.6rem 1rem; flex-wrap: wrap; padding: 0.7rem 0.9rem; border: 1px solid var(--border); border-radius: var(--radius); }
	li > div { flex: 1 1 18rem; display: grid; gap: 0.15rem; }
	.row { display: flex; gap: 0.5rem; flex-wrap: wrap; }
	@media print {
		.make, .row { display: none; }
		.summary.empty { display: none; }
	}
</style>
