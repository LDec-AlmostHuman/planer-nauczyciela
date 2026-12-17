/**
 * Phase 17 (the pilot teacher, 2026-11-10): read a teacher's own rozkład in the browser - no retyping.
 * PDF: the text layer via pdf.js (rows rebuilt from the item positions); scans and photos:
 * Tesseract (tesseract.js, Polish model, page mode 4 = one column of rows - mode 3 broke the
 * bordered table in tests on the pilot teacher's scan). Everything runs on the teacher's computer, offline
 * (assets in /ocr, see scripts/copy-ocr-assets.mjs). The server only parses the resulting text.
 */
import { base } from '#lib/paths.ts';

export type Progress = (stage: 'pdf' | 'ocr', done: number, total: number) => void;

/** One line per visual row of a PDF text layer ("" when the PDF has no text layer). */
export async function pdfText(data: ArrayBuffer): Promise<string> {
	const pdf = await openPdf(data);
	const lines: string[] = [];
	for (let p = 1; p <= pdf.numPages; p++) {
		const content = await (await pdf.getPage(p)).getTextContent();
		const items: TextItem[] = content.items.flatMap((i) =>
			'str' in i && i.str.trim() ? [{ str: i.str, transform: i.transform as number[] }] : []
		);
		lines.push(...rows(items));
	}
	return lines.join('\n');
}

type TextItem = { str: string; transform: number[] };

/** Items on (almost) the same baseline form a row, read left to right; rows top to bottom. */
export function rows(items: TextItem[]): string[] {
	const groups: { y: number; items: TextItem[] }[] = [];
	for (const it of items) {
		const y = it.transform[5];
		const row = groups.find((g) => Math.abs(g.y - y) < 4);
		if (row) row.items.push(it);
		else groups.push({ y, items: [it] });
	}
	groups.sort((a, b) => b.y - a.y);
	return groups.map((g) =>
		g.items
			.sort((a, b) => a.transform[4] - b.transform[4])
			.map((i) => i.str.trim())
			.join(' ')
	);
}

/** OCR of a photo or image file. */
export async function ocrImage(image: Blob, progress?: Progress): Promise<string> {
	const worker = await ocrWorker();
	try {
		progress?.('ocr', 0, 1);
		const text = (await worker.recognize(image)).data.text;
		progress?.('ocr', 1, 1);
		return text;
	} finally {
		await worker.terminate();
	}
}

/** OCR of a scanned PDF: every page rendered at 300 dpi, then read by Tesseract. */
export async function ocrPdf(data: ArrayBuffer, progress?: Progress): Promise<string> {
	const pdf = await openPdf(data);
	const worker = await ocrWorker();
	const pages: string[] = [];
	try {
		for (let p = 1; p <= pdf.numPages; p++) {
			progress?.('ocr', p - 1, pdf.numPages);
			const page = await pdf.getPage(p);
			const viewport = page.getViewport({ scale: 300 / 72 });
			const canvas = document.createElement('canvas');
			canvas.width = Math.ceil(viewport.width);
			canvas.height = Math.ceil(viewport.height);
			await page.render({ canvas, viewport }).promise;
			pages.push((await worker.recognize(canvas)).data.text);
		}
		progress?.('ocr', pdf.numPages, pdf.numPages);
		return pages.join('\n');
	} finally {
		await worker.terminate();
	}
}

async function openPdf(data: ArrayBuffer) {
	const pdfjs = await import('pdfjs-dist');
	const worker = await import('pdfjs-dist/build/pdf.worker.min.mjs?url');
	pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
	// A copy: pdf.js transfers the buffer to its worker, and the OCR pass needs it again.
	return pdfjs.getDocument({ data: data.slice(0) }).promise;
}

async function ocrWorker() {
	const { createWorker, PSM } = await import('tesseract.js');
	const worker = await createWorker('pol', 1, {
		workerPath: `${base}/ocr/worker.min.js`,
		corePath: `${base}/ocr/`,
		langPath: `${base}/ocr`,
		gzip: true,
		workerBlobURL: false,
		cacheMethod: 'none'
	});
	await worker.setParameters({ tessedit_pageseg_mode: PSM.SINGLE_COLUMN, preserve_interword_spaces: '1' });
	return worker;
}
