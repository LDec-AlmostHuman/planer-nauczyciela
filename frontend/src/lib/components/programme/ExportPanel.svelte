<script lang="ts">
	import { apiHref } from '#lib/demo.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';

	/** Teacher pack downloads; the backend sends each file as an attachment. */
	let { programmeId, hasMaterials }: { programmeId: string; hasMaterials: boolean } = $props();

	type ExportFile = { file: string; label: TKey; desc: TKey };

	const FILES: ExportFile[] = [
		{ file: 'rozklad.docx', label: 'exports.rozkladDocx', desc: 'exports.rozkladDocxDesc' },
		{ file: 'konspekty.docx', label: 'exports.konspektyDocx', desc: 'exports.konspektyDocxDesc' },
		{ file: 'rozklad.pdf', label: 'exports.rozkladPdf', desc: 'exports.rozkladPdfDesc' },
		// Phase 17: the simple rozkład is the teacher's own layout; the detailed one has more.
		{ file: 'rozklad-szczegolowy.docx', label: 'exports.rozkladDetailDocx', desc: 'exports.rozkladDetailDocxDesc' },
		{ file: 'rozklad-szczegolowy.pdf', label: 'exports.rozkladDetailPdf', desc: 'exports.rozkladDetailPdfDesc' },
		{ file: 'lekcje.ics', label: 'exports.ics', desc: 'exports.icsDesc' }
	];

	/** Phase 05 documents, offered only once the unit materials exist. */
	const MATERIAL_FILES: ExportFile[] = [
		{ file: 'pakiet-ucznia.docx', label: 'exports.pakietUcznia', desc: 'exports.pakietUczniaDesc' },
		{ file: 'korepetycje.docx', label: 'exports.korepetycje', desc: 'exports.korepetycjeDesc' },
		{ file: 'klucz-odpowiedzi.docx', label: 'exports.kluczOdpowiedzi', desc: 'exports.kluczOdpowiedziDesc' },
		{ file: 'plan-wynikowy.docx', label: 'exports.planWynikowy', desc: 'exports.planWynikowyDesc' }
	];

	const files = $derived(hasMaterials ? [...FILES, ...MATERIAL_FILES] : FILES);
</script>

<section class="card">
	<h2>{t('exports.title')}</h2>
	<p class="lead">{t('exports.lead')}</p>
	<ul class="list">
		{#each files as f (f.file)}
			<li>
				<div>
					<strong>{t(f.label)}</strong>
					<div class="muted">{t(f.desc)}</div>
				</div>
				<a class="btn secondary" href={apiHref(`/api/programmes/${programmeId}/export/${f.file}`)} download={f.file}>
					{t('exports.download')}
				</a>
			</li>
		{/each}
	</ul>
	<p class="muted note">{t('studio.handOutHint')}</p>
	<p class="muted note">{t('exports.aiNote')}</p>
	<div class="share">
		<h3>{t('exports.shareTitle')}</h3>
		<!-- Placement only (user decision 2026-10-09): the integration depends on the school's tools. -->
		<button class="btn secondary" type="button" disabled>
			{t('exports.shareWhatsapp')} <span class="soon">{t('exports.soon')}</span>
		</button>
		<p class="muted note">{t('exports.shareNote')}</p>
	</div>
</section>

<style>
	li { align-items: center; flex-wrap: nowrap; }
	li > div { flex: 1; min-width: 0; }
	li > .btn { flex: none; }
	.note { margin: 0.75rem 0 0; }
	.share { margin-top: 1.25rem; padding-top: 1rem; border-top: 1px solid var(--border); }
	.share h3 { margin: 0 0 0.5rem; font-size: 1rem; }
	.soon { font-size: 0.75rem; font-weight: 400; margin-left: 0.35rem; padding: 0.05rem 0.4rem; border-radius: 999px; background: var(--accent-soft); }
</style>
