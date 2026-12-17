// Phase 22 (D1, the pilot teacher's prototype: what the pupils get): "Pobierz materiały dla ucznia" and
// "Pobierz wersję dostosowaną" - one HTML file drawn in the browser by the pupils' page
// components (`components/pupil/page/`, Phase 23 shows the same), with its stylesheet inside. It
// works in the static demo too: nothing is asked of the server.
import { flushSync, mount, unmount } from 'svelte';
import PupilPage from './components/pupil/page/PupilPage.svelte';
import { currentLocale, t } from './i18n/translations';
import css from './pupil-page.css?raw';
import { offlinePage, pupilFileName, pupilKinds } from './pupil-page';
import { isGenerated, MATERIAL_KINDS } from './studio-kinds';
import type { Design, Material } from './studio-types';

/** The pack's approved pupils' materials (in its scope), in the pupils' order; or the adapted
 * version alone. */
export function pupilMaterials(design: Design, adapted: boolean): Material[] {
	const scope = (design.proposal?.pack_scope.length ? design.proposal.pack_scope : MATERIAL_KINDS).filter(isGenerated);
	const ok = design.materials.filter((m) => m.approved && scope.includes(m.kind));
	return pupilKinds(
		ok.map((m) => m.kind),
		adapted
	).flatMap((k) => ok.filter((m) => m.kind === k));
}

/** The offline page of the materials, as an HTML document. */
export function pupilPageHtml(topic: string, materials: Material[], adapted: boolean): string {
	const target = document.createElement('div');
	const app = mount(PupilPage, { target, props: { topic, materials, adapted, offline: true } });
	flushSync();
	const body = target.innerHTML;
	void unmount(app);
	const title = `${topic} - ${t(adapted ? 'pupilPage.kickerAdapted' : 'pupilPage.kicker')}`;
	return offlinePage({ lang: currentLocale(), title, css, body });
}

/** Save the page as a file ("uczen-<temat>.html"). */
export function downloadPupilPage(design: Design, adapted: boolean): void {
	const html = pupilPageHtml(design.topic, pupilMaterials(design, adapted), adapted);
	const url = URL.createObjectURL(new Blob([html], { type: 'text/html;charset=utf-8' }));
	const a = document.createElement('a');
	a.href = url;
	a.download = pupilFileName(design.topic, adapted);
	document.body.append(a);
	a.click();
	a.remove();
	setTimeout(() => URL.revokeObjectURL(url), 1000);
}
