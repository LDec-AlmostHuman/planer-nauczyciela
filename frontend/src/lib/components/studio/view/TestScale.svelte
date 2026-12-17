<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { TestContent } from '#lib/studio-types.ts';

	/** Phase 21 (the pilot teacher: "Sprawdzian"): the grading scale and the points each grade needs in each
	 * group (rounded up, the same rule as the teacher's key). */
	let { content }: { content: TestContent } = $props();

	const groups = $derived(
		content.variants.map((v) => ({ name: v.name, points: v.questions.reduce((n, q) => n + (q.points || 0), 0) }))
	);
	const needs = (points: number, percent: number) => Math.ceil((points * percent) / 100);
</script>

<h4>{t('studio.testScale')}</h4>
<div class="wrap">
	<table>
		<thead>
			<tr>
				<th scope="col">{t('studio.testGrade')}</th>
				<th scope="col">{t('studio.testFromPercent')}</th>
				{#each groups as g (g.name)}<th scope="col">{t('studio.testScaleGroup', { name: g.name, points: g.points })}</th>{/each}
			</tr>
		</thead>
		<tbody>
			{#each content.scale as s, i (i)}
				<tr>
					<td>{s.grade}</td>
					<td>{t('studio.testScaleFrom', { p: s.from_percent })}</td>
					{#each groups as g (g.name)}<td>{t('studio.testPoints', { n: needs(g.points, s.from_percent) })}</td>{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	h4 { font-size: 0.95rem; margin: 0.75rem 0 0.35rem; }
	.wrap { overflow-x: auto; }
	table { border-collapse: collapse; font-size: 0.9rem; }
	th, td { border: 1px solid var(--border); padding: 0.25rem 0.6rem; text-align: left; }
	th { font-weight: 600; }
</style>
