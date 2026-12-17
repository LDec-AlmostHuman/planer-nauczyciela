// Phase 17: Tesseract (tesseract.js) runs in the browser to read a teacher's scanned or
// photographed rozkład - offline, on any chip. Its worker, WebAssembly cores and the Polish
// model are served from /ocr (same origin, no CDN). Runs before every build ("prebuild").
// The static read-only demo cannot import files, so it gets no OCR assets (smaller zip).
import { cpSync, mkdirSync, rmSync } from 'node:fs';

const out = 'static/ocr';
rmSync(out, { recursive: true, force: true });
if (process.env.VITE_STATIC_DEMO === '1') process.exit(0);
mkdirSync(out, { recursive: true });
const nm = 'node_modules';
cpSync(`${nm}/tesseract.js/dist/worker.min.js`, `${out}/worker.min.js`);
for (const v of ['tesseract-core-lstm', 'tesseract-core-simd-lstm', 'tesseract-core-relaxedsimd-lstm']) {
	cpSync(`${nm}/tesseract.js-core/${v}.wasm.js`, `${out}/${v}.wasm.js`);
}
cpSync(`${nm}/@tesseract.js-data/pol/4.0.0_best_int/pol.traineddata.gz`, `${out}/pol.traineddata.gz`);
console.log('OCR assets copied to', out);
