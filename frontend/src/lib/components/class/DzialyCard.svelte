<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 25 B4 (2026-12-12, the user: "Yes, a 'Działy w tym roku' choice"): the działy of the
	 * class's podstawa it covers this school year - the year plan, the requirements map and the
	 * studio use only those. Folded, like the class's details; shown when the podstawa has at least
	 * two działy. The class's teacher ticks them; others see the choice.
	 */
	let { classId, owner }: { classId: string; owner: boolean } = $props();

	type Dzial = { code: string; title: string };
	type Dzialy = { dzialy: Dzial[]; chosen: string[] };
	let data = $state<Dzialy | null>(null);
	let ticked = $state<string[]>([]);
	let busy = $state(false);
	let error = $state('');
	let saved = $state(false);
	const url = $derived(`/api/classes/${classId}/dzialy`);

	onMount(async () => {
		try {
			show(await api<Dzialy>('GET', url));
		} catch {
			// No podstawa to split (or the static demo): no card.
			data = null;
		}
	});

	function show(d: Dzialy) {
		data = d;
		ticked = [...d.chosen];
	}

	const summary = $derived(
		!data || !ticked.length || ticked.length === data.dzialy.length
			? t('classes.dzialyAll', { n: data?.dzialy.length ?? 0 })
			: t('classes.dzialySome', { k: ticked.length, n: data.dzialy.length })
	);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		saved = false;
		try {
			show(await api<Dzialy>('PUT', url, { codes: ticked }));
			saved = true;
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

{#if data && data.dzialy.length > 1}
	<section class="card" aria-labelledby="dzialy-title">
		<details>
			<summary><h2 id="dzialy-title">{t('classes.dzialyTitle')}</h2>{' '}<span class="muted">{summary}</span></summary>
			<p class="muted hint">{t('classes.dzialyHint')}</p>
			<form onsubmit={save}>
				<fieldset disabled={!owner || busy} aria-labelledby="dzialy-title">
					<div class="list">
						{#each data.dzialy as d (d.code)}
							<label class="check">
								<input type="checkbox" value={d.code} bind:group={ticked} onchange={() => (saved = false)} />
								<span><span class="code">{d.code}</span> {d.title}</span>
							</label>
						{/each}
					</div>
				</fieldset>
				{#if owner}
					<div class="actions">
						<button type="submit" class="btn" disabled={busy}>{t('classes.dzialySave')}</button>
						<button type="button" class="btn secondary" disabled={busy} onclick={() => ((ticked = data ? data.dzialy.map((d) => d.code) : []), (saved = false))}>{t('classes.dzialyEvery')}</button>
						<button type="button" class="btn secondary" disabled={busy} onclick={() => ((ticked = []), (saved = false))}>{t('classes.dzialyNone')}</button>
					</div>
				{/if}
				{#if saved}<p class="notice ok" role="status">{t('classes.dzialySaved')}</p>{/if}
				{#if error}<p class="notice error">{error}</p>{/if}
			</form>
		</details>
	</section>
{/if}

<style>
	summary { cursor: pointer; }
	summary h2 { display: inline; margin: 0 0.5rem 0 0.25rem; font-size: 1.15rem; }
	.hint { font-size: 0.9rem; margin: 0.75rem 0; }
	fieldset { border: 0; padding: 0; margin: 0; min-width: 0; }
	.list { display: grid; grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr)); gap: 0.35rem 1rem; max-height: 24rem; overflow-y: auto; padding: 0.25rem 0; }
	.check { display: flex; gap: 0.5rem; align-items: flex-start; }
	.check input { margin-top: 0.2rem; }
	.code { font-family: var(--mono, monospace); font-size: 0.85rem; color: var(--muted); }
	.actions { display: flex; gap: 0.75rem; margin-top: 0.75rem; flex-wrap: wrap; }
</style>
