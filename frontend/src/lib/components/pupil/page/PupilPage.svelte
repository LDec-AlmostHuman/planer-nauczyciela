<script lang="ts">
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import type { Material } from '#lib/studio-types.ts';
	import PupilMaterial from './PupilMaterial.svelte';

	/**
	 * Phase 22 (D1-D2, the pilot teacher's prototype: the pupils' side): the lesson's pupils' materials on one
	 * page - the topic, the contents and each material in its section. The offline download
	 * renders it now; the pupils' module of Phase 23 will show it (as tabs) with the same
	 * stylesheet, `pupil-page.css`. `materials` are already chosen and ordered (`pupilKinds`);
	 * `offline` adds the line that the downloaded file works without the internet.
	 */
	let {
		topic,
		materials,
		adapted = false,
		offline = false
	}: { topic: string; materials: Material[]; adapted?: boolean; offline?: boolean } = $props();

	/** The pupils' name of a kind ("Powtórka" for the exit ticket); only pupils' kinds come here. */
	const kindName = (kind: string) => t(`pupilPage.kind_${kind}` as TKey);
</script>

<article class="pp">
	<header class="pp-head">
		<p class="pp-kicker">{t(adapted ? 'pupilPage.kickerAdapted' : 'pupilPage.kicker')}</p>
		<h1>{topic}</h1>
	</header>
	{#if materials.length > 1}
		<nav class="pp-toc" aria-labelledby="pp-toc-title">
			<h2 id="pp-toc-title">{t('pupilPage.contents')}</h2>
			<ol>
				{#each materials as m (m.kind)}<li><a href="#pp-{m.kind}">{kindName(m.kind)}</a></li>{/each}
			</ol>
		</nav>
	{/if}
	{#each materials as m (m.kind)}
		<section class="pp-part" id="pp-{m.kind}" aria-labelledby="pp-{m.kind}-title">
			<h2 id="pp-{m.kind}-title">{kindName(m.kind)}</h2>
			<PupilMaterial material={m} />
		</section>
	{/each}
	<footer class="pp-foot">
		<p>{t('pupilPage.aiNotice')}</p>
		{#if offline}<p>{t('pupilPage.offline')}</p>{/if}
	</footer>
</article>
