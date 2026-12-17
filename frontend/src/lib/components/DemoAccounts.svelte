<script lang="ts">
	// Demo logins for testing. The list is empty (and nothing renders) unless the server has
	// PORTAL_DEMO_ACCOUNTS set - never in production.
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';

	type Account = { label: string; email: string; password: string };
	let { onpick }: { onpick: (email: string, password: string) => void } = $props();
	let accounts = $state<Account[]>([]);

	onMount(async () => {
		try {
			accounts = (await api<{ accounts: Account[] }>('GET', '/api/demo')).accounts;
		} catch {
			accounts = [];
		}
	});
</script>

{#if accounts.length > 0}
	<div class="notice warn demo">
		<strong>{t('auth.demoTitle')}</strong>
		<p class="muted">{t('auth.demoHint')}</p>
		<ul class="list">
			{#each accounts as a (a.email)}
				<li>
					<span>{a.label} <span class="muted">{a.email}</span> <span class="code">{a.password}</span></span>
					<button type="button" class="btn secondary" onclick={() => onpick(a.email, a.password)}>
						{t('auth.demoUse')}
					</button>
				</li>
			{/each}
		</ul>
	</div>
{/if}

<style>
	.demo { margin-top: 1rem; }
	.demo p { margin: 0.25rem 0 0.5rem; }
</style>
