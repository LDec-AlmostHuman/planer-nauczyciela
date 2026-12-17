<script lang="ts">
	import { api } from '#lib/api.ts';
	import { apiHref } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { ocrImage, ocrPdf, pdfText } from '#lib/rozklad-read.ts';
	import { asLines } from '#lib/plan-topics.ts';
	import RozkladCheck from './RozkladCheck.svelte';

	/**
	 * Phase 17 (the pilot teacher): the topics of the teacher's own rozkład read from an attached file - Word
	 * on the server, PDF text layer or Tesseract OCR in the browser - checked and edited by the
	 * teacher, then turned into the class plan. `hasPlan`: ask before replacing an existing plan.
	 */
	type ClassFile = { id: string; file_name: string };
	// Phase 22 (C3): each topic with its hours ("2 godz." in an hours column or after the topic).
	type Parsed = { topics: { topic: string; hours: number }[]; numbering: number };
	let {
		classId,
		file,
		hasPlan,
		onimported,
		onfail
	}: { classId: string; file: ClassFile; hasPlan: boolean; onimported: () => void; onfail: (e: unknown) => void } =
		$props();

	let busy = $state(false);
	let status = $state('');
	let topics = $state<string | null>(null);
	/** Phase 22 (C4): each reading re-creates the check list (`RozkladCheck`). */
	let reads = $state(0);
	let done = $state(false);
	const name = $derived(file.file_name.toLowerCase());
	const isPdf = $derived(name.endsWith('.pdf'));
	const isImage = $derived(/\.(jpe?g|png|webp|heic)$/.test(name));
	// Read on the server (user 2026-11-10: text formats are reliable, Excel is a must).
	const isText = $derived(/\.(docx|xlsx|csv|txt|md)$/.test(name));
	let viaOcr = $state(false);

	async function parse(text: string): Promise<Parsed> {
		return api<Parsed>('POST', '/api/rozklad/parse', { text });
	}

	async function bytes(): Promise<Blob> {
		const res = await fetch(apiHref(`/api/classes/${classId}/files/${file.id}`));
		if (!res.ok) throw new Error(String(res.status));
		return res.blob();
	}

	const ocrProgress = (_: string, n: number, total: number) => {
		status = t('programme.importOcr', { n: Math.min(n + 1, total), total });
	};

	/** Read: Word on the server; PDF text layer if its numbering is clean, else OCR; images OCR. */
	async function read(forceOcr = false) {
		busy = true;
		done = false;
		viaOcr = false;
		status = t('programme.importReading');
		try {
			let parsed: Parsed = { topics: [], numbering: 0 };
			if (isText) {
				const r = await api<{ text: string | null }>('GET', `/api/classes/${classId}/files/${file.id}/text`);
				if (r.text) parsed = await parse(r.text);
			} else if (isPdf) {
				const data = await (await bytes()).arrayBuffer();
				if (!forceOcr) parsed = await parse(await pdfText(data));
				// A scan's own text layer has noisy numbers - read it again with Tesseract.
				if (forceOcr || parsed.topics.length < 3 || parsed.numbering < 0.95) {
					viaOcr = true;
					parsed = await parse(await ocrPdf(data, ocrProgress));
				}
			} else if (isImage) {
				viaOcr = true;
				parsed = await parse(await ocrImage(await bytes(), ocrProgress));
			} else {
				status = t('programme.importUnsupported');
				return;
			}
			// A topic of several hours shows as "Temat (2 godz.)" - the form the server reads back
			// (and the simple rozkład prints), so the teacher can change the hours in the list.
			topics = asLines(parsed.topics);
			reads++;
			status = parsed.topics.length ? t('programme.importFound', { n: parsed.topics.length }) : t('programme.importNone');
		} catch (e) {
			status = '';
			onfail(e);
		} finally {
			busy = false;
		}
	}

	function imported() {
		done = true;
		topics = null;
		status = t('programme.importDone');
		onimported();
	}
</script>

<div class="import">
	{#if topics === null}
		<button type="button" class="btn secondary" onclick={() => read()} disabled={busy}>{t('programme.importRead')}</button>
	{/if}
	{#if status}<p class={done ? 'notice ok' : 'muted'} role="status">{status}</p>{/if}
	{#if viaOcr && topics !== null}<p class="notice warn">{t('programme.importOcrHint')}</p>{/if}
	{#if topics !== null}
		{#key reads}
			<RozkladCheck
				id="imp-{file.id}"
				{classId}
				{hasPlan}
				initial={topics}
				source={file.file_name}
				replaceAsk={t('programme.importReplace')}
				oncancel={() => ((topics = null), (status = ''))}
				onimported={imported}
				{onfail}
			>
				{#snippet extra()}
					{#if isPdf}
						<button type="button" class="btn secondary" onclick={() => read(true)} disabled={busy}>{t('programme.importOcrAgain')}</button>
					{/if}
				{/snippet}
			</RozkladCheck>
		{/key}
	{/if}
</div>

<style>
	.import { display: grid; gap: 0.5rem; margin: 0.3rem 0 0.8rem; }
	.import p { margin: 0; }
</style>
