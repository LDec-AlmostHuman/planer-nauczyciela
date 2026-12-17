<script lang="ts">
	import './table.css';
	import { fmtDate, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { lessonSeconds, minutes, type PupilReport, type ReportLesson } from '#lib/report.ts';

	/** Step A4: the lessons the pupil was in (newest first) - the parts, the time, the check. */
	let { report }: { report: PupilReport } = $props();

	const lessons = $derived([...report.lessons].reverse());

	const time = (s: number) => (s < 60 ? t('report.under') : t('report.min', { n: minutes(s) }));
	const part = (code: string) => (code === 'check' ? t('pupilClass.tab_check') : t(`pupilPage.kind_${code}` as TKey));

	function check(l: ReportLesson): string {
		const c = l.check;
		if (!c) return '-';
		const said: string[] = [];
		if (c.first_right !== null) {
			said.push(
				c.first_right
					? t('report.firstRight')
					: c.right
						? t('report.laterRight', { n: c.tries })
						: t('report.notRight', { n: c.tries })
			);
		}
		if (c.items) said.push(t('report.ticked', { a: c.ticked, b: c.items }));
		return said.join('; ') || '-';
	}
</script>

<section class="card lessons" aria-labelledby="lessons-title">
	<h2 id="lessons-title">{t('report.lessonsTitle')}</h2>
	{#if !lessons.length}
		<p class="muted">{t('report.lessonsNone')}</p>
	{:else}
		<table class="report-table">
			<thead>
				<tr>
					<th scope="col">{t('report.colLesson')}</th>
					<th scope="col" class="num">{t('report.colTime')}</th>
					<th scope="col">{t('report.colParts')}</th>
					<th scope="col">{t('report.colCheck')}</th>
				</tr>
			</thead>
			<tbody>
				{#each lessons as l (l.design_id)}
					<tr>
						<th scope="row">
							<a href={to(`/studio/${l.design_id}`)}>{l.topic}</a>
							<small class="muted">
								{[
									fmtDate(l.day),
									l.days === 1 ? t('report.visits_one') : t('report.visits_many', { n: l.days }),
									l.own ? t('report.own') : '',
									l.shared ? '' : t('report.unshared')
								]
									.filter(Boolean)
									.join(' · ')}
							</small>
						</th>
						<td class="num" data-label={t('report.colTime')}>{time(lessonSeconds(l))}</td>
						<td data-label={t('report.colParts')}>
							<ul>
								{#each l.parts as p (p.part)}<li>{t('report.partLine', { part: part(p.part), time: time(p.seconds) })}</li>{/each}
							</ul>
						</td>
						<td data-label={t('report.colCheck')}>{check(l)}</td>
					</tr>
				{/each}
			</tbody>
		</table>
	{/if}
</section>

<style>
	h2 { margin: 0 0 0.6rem; }
	section > p { margin: 0; }
</style>
