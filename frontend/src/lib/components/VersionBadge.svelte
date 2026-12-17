<script lang="ts">
	// Discreet build badge, top right. Version comes from the runtime environment via the API.
	import { onMount } from 'svelte';
	import { api } from '#lib/api.ts';

	let version = $state('');
	let build = $state('');

	onMount(async () => {
		try {
			const v = await api<{ version: string; build: string }>('GET', '/api/version');
			version = v.version;
			build = v.build;
		} catch {
			// Badge is optional - stay empty when the API is unreachable.
		}
	});
</script>

{#if build}
	<span class="ver">v{version}.<b>{build}</b></span>
{/if}

<style>
	.ver { position: absolute; top: 4px; right: 8px; font-size: 6pt; color: var(--muted); letter-spacing: 0.02em; }
	.ver b { font-size: 8pt; font-weight: inherit; }
</style>
