<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { lights, ready, type KitStatus, type LightRow } from '#lib/kit-status.ts';

	/**
	 * Laptop kit status lights (Phase 15): portal, database, AI gateway, Bielik, offline-ready.
	 * Hidden unless the portal runs in kit mode. Polls every 4 s while getting ready (first start:
	 * model download), every 30 s once everything is green. Click for the details.
	 */
	let status = $state<KitStatus | null>(null);
	let kit = $state(false);
	let failed = $state(false);
	let open = $state(false);

	const rows = $derived(lights(failed ? null : status));
	const allReady = $derived(!failed && status !== null && ready(rows));
	const downloading = $derived(rows.some((r) => r.detail === 'downloading'));
	// Phase 21: a kit started for Claude / ChatGPT is ready "przez internet", not offline;
	// Phase 22: one started for the teacher's own chat is ready "w czacie".
	const cloudKit = $derived(status?.kit_ai === 'cloud');
	const chatKit = $derived(status?.kit_ai === 'chat');
	const readyText = $derived(chatKit ? 'kit.summaryReadyChat' : cloudKit ? 'kit.summaryReadyCloud' : 'kit.summaryReady');
	const summary = $derived(failed ? t('kit.summaryOff') : allReady ? t(readyText) : t('kit.summaryWait'));

	function label(r: LightRow): string {
		if (r.key === 'model' && chatKit) return t('kit.modelChat');
		return r.key === 'model' && cloudKit ? t('kit.modelCloud') : t(`kit.${r.key}` as TKey);
	}

	function detail(r: LightRow): string {
		if (r.detail) return t(`kit.${r.key}_${r.detail}` as TKey, { percent: r.percent ?? 0 });
		return t(`kit.${r.light}` as TKey);
	}

	onMount(() => {
		if (STATIC_DEMO) return;
		let timer: ReturnType<typeof setTimeout> | undefined;
		let stopped = false;
		async function poll() {
			try {
				status = await api<KitStatus>('GET', '/api/meta/status');
				kit = status.kit;
				failed = false;
			} catch {
				failed = true;
			}
			if (!stopped && kit) timer = setTimeout(poll, allReady ? 30_000 : 4_000);
		}
		poll();
		return () => {
			stopped = true;
			clearTimeout(timer);
		};
	});
</script>

{#if kit}
	<div class="kit">
		<button class="lights" aria-expanded={open} aria-label={t('kit.label')} onclick={() => (open = !open)}>
			{#each rows as r (r.key)}<span class="dot {r.light}"></span>{/each}
			<span class="sum">{summary}</span>
		</button>
		{#if open}
			<div class="panel card" role="status">
				<ul>
					{#each rows as r (r.key)}
						<li><span class="dot {r.light}"></span><span>{label(r)}</span><span class="muted">{detail(r)}</span></li>
					{/each}
				</ul>
				{#if downloading}<p class="muted">{t('kit.firstRunHint')}</p>{/if}
			</div>
		{/if}
	</div>
{/if}

<style>
	.kit { position: relative; }
	.lights {
		display: flex; align-items: center; gap: 0.3rem; padding: 0.3rem 0.6rem; border-radius: 999px;
		border: 1px solid var(--border); background: var(--surface); color: var(--muted); font: inherit; font-size: 0.85rem; cursor: pointer;
	}
	.sum { margin-left: 0.3rem; white-space: nowrap; }
	.dot { width: 0.6rem; height: 0.6rem; border-radius: 999px; flex: none; display: inline-block; }
	.dot.ok { background: var(--accent); }
	.dot.wait { background: var(--warn-border); }
	.dot.off { background: var(--danger); }
	.panel { position: absolute; right: 0; top: calc(100% + 0.4rem); z-index: 20; min-width: 18rem; max-width: calc(100vw - 2rem); }
	.panel ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.45rem; }
	.panel li { display: grid; grid-template-columns: auto auto 1fr; align-items: center; gap: 0.5rem; }
	.panel li .muted { text-align: right; }
	.panel p { margin: 0.7rem 0 0; font-size: 0.85rem; }
	/* Phones: dots only, the summary moves into the panel. */
	@media (max-width: 600px) {
		.sum { display: none; }
	}
</style>
