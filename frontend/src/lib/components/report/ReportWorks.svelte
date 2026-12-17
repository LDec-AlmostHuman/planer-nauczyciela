<script lang="ts">
	import './table.css';
	import { fmtStamp, t, type TKey } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import type { PupilReport } from '#lib/report.ts';

	/** Step A4: the class's homework and tests and how this pupil did (newest first). */
	let { report, classId }: { report: PupilReport; classId: string } = $props();

	const works = $derived([...report.works].reverse());
</script>

<section class="card works" aria-labelledby="works-title">
	<h2 id="works-title">{t('report.worksTitle')}</h2>
	{#if !works.length}
		<p class="muted">{t('report.worksNone')}</p>
	{:else}
		<table class="report-table">
			<thead>
				<tr>
					<th scope="col">{t('report.colWork')}</th>
					<th scope="col">{t('report.colState')}</th>
					<th scope="col">{t('report.colPoints')}</th>
					<th scope="col">{t('report.colMark')}</th>
				</tr>
			</thead>
			<tbody>
				{#each works as w (w.id)}
					<tr>
						<th scope="row">
							<a href={to(`/classes/${classId}/homework/${w.id}`)}>{w.title}</a>
							<small class="muted">{fmtStamp(w.submitted_at ?? w.given_at)}</small>
						</th>
						<td data-label={t('report.colState')}>{t(`homework.wstate_${w.state}` as TKey)}</td>
						<td data-label={t('report.colPoints')}>
							<div>
								<span class="num">{w.points === null ? '-' : t('report.pointsOf', { points: w.points, max: w.max })}</span>
								{#if w.points !== null && !w.graded}<small class="muted">{t('report.toGrade')}</small>{/if}
							</div>
						</td>
						<td data-label={t('report.colMark')}>{w.mark || (w.feedback ? t('report.ofTeacher') : '-')}</td>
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
