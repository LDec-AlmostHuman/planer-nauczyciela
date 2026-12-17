<script lang="ts">
	import { coverScheme, titleLayout } from '#lib/cover.ts';
	import { t } from '#lib/i18n/translations.ts';
	import type { Reading } from '#lib/types.ts';

	// `photo`: URL of a real book photo (e.g. /covers/<code>.jpg). When given it replaces the drawn
	// typographic cover, so real covers can be added later without touching the views.
	let {
		reading,
		size = 'small',
		photo
	}: { reading: Reading; size?: 'small' | 'large'; photo?: string } = $props();

	const label = $derived(t('readings.coverLabel', { title: reading.title, author: reading.author }));
	const scheme = $derived(coverScheme(reading.code));
	const title = $derived(titleLayout(reading.title));
	const authorSize = $derived(reading.author.length > 22 ? 11 : 13);
</script>

{#if photo}
	<img class="cover {size}" src={photo} alt={label} />
{:else}
	<svg class="cover {size} s-{scheme}" viewBox="0 0 200 300" role="img" aria-label={label}>
		<rect class="bg" width="200" height="300" rx="4" />
		<path class="spine" d="M4 0h5v300H4a4 4 0 0 1-4-4V4a4 4 0 0 1 4-4z" />
		<rect class="frame" x="18" y="14" width="172" height="272" stroke-width="1.6" />
		<rect class="frame" x="23" y="19" width="162" height="262" stroke-width="0.6" />
		<path class="ink" d="M104 8l7 6-7 6-7-6z" />
		<path class="ink" d="M104 280l7 6-7 6-7-6z" />
		{#if size === 'large'}
			<text class="ink serif" x="104" y="62" font-size={authorSize} text-anchor="middle">{reading.author}</text>
			<line class="frame" x1="66" y1="82" x2="142" y2="82" stroke-width="0.8" />
			<path class="ink" d="M104 78l4 4-4 4-4-4z" />
			<line class="frame" x1="66" y1="220" x2="142" y2="220" stroke-width="0.8" />
			<path class="ink" d="M104 216l4 4-4 4-4-4z" />
			<text class="ink serif" x="104" y="252" font-size="14" text-anchor="middle">{reading.year}</text>
		{/if}
		<text class="ink serif title" x="104" y={title.y} font-size={title.size} text-anchor="middle">
			{#each title.lines as line, i (i)}
				<tspan x="104" dy={i === 0 ? 0 : title.lineHeight}>{line}</tspan>
			{/each}
		</text>
	</svg>
{/if}

<style>
	.cover { display: block; flex: none; height: auto; border-radius: 3px; box-shadow: var(--shadow); }
	.small { width: 2.75rem; }
	.large { width: 8.5rem; }
	img.cover { aspect-ratio: 2 / 3; object-fit: cover; }
	.serif { font-family: Georgia, 'Times New Roman', serif; }
	.title { font-weight: 600; }
	.bg { fill: var(--cover-bg); }
	.ink { fill: var(--cover-ink); }
	.frame { fill: none; stroke: var(--cover-ink); }
	.spine { fill: rgb(0 0 0 / 0.22); }
	/* Fixed book palette (same in light and dark mode, like a printed cover). */
	.s-green { --cover-bg: #1f4d3a; --cover-ink: #d8b25c; }
	.s-crimson { --cover-bg: #8a1c2b; --cover-ink: #f3e5c4; }
	.s-navy { --cover-bg: #1d3557; --cover-ink: #e9d8a6; }
	.s-plum { --cover-bg: #4b2346; --cover-ink: #ecd3a4; }
	.s-ochre { --cover-bg: #8f5420; --cover-ink: #fbefd6; }
	.s-slate { --cover-bg: #2f3e46; --cover-ink: #d6e0d0; }
	.s-teal { --cover-bg: #1d5c63; --cover-ink: #f1e3c2; }
	.s-ink { --cover-bg: #23211d; --cover-ink: #c9a45c; }
</style>
