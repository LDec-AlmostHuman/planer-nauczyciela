<script lang="ts">
	// "How to connect the school system": base URL, auth header, the read-only v1 endpoints, iCal feed.
	import { t, type TKey } from '#lib/i18n/translations.ts';

	// Technical paths, not UI copy (public API v1, Phase 06). SSR is off, so window is available.
	const base = `${window.location.origin}/api/v1`;
	const ENDPOINTS: { path: string; key: TKey }[] = [
		{ path: '/classes', key: 'apikeys.epClasses' },
		{ path: '/classes/{id}', key: 'apikeys.epClass' },
		{ path: '/classes/{id}/lessons', key: 'apikeys.epLessons' },
		{ path: '/classes/{id}/calendar.ics', key: 'apikeys.epCalendar' }
	];
	// Calendar apps cannot send headers: the backend accepts ?key= on the .ics endpoint only.
	const feed = `${base}/classes/{id}/calendar.ics?key=<${t('apikeys.keyPlaceholder')}>`;
</script>

<section class="card">
	<h2>{t('apikeys.howTitle')}</h2>
	<p class="lead">{t('apikeys.howLead')}</p>
	<p>{t('apikeys.baseUrl')} <span class="code url">{base}</span></p>
	<p>{t('apikeys.authHeader')} <span class="code">{t('apikeys.authValue')}</span></p>
	<p>{t('apikeys.endpoints')}</p>
	<ul class="list">
		{#each ENDPOINTS as ep (ep.path)}
			<li>
				<span class="code">GET {ep.path}</span>
				<span class="muted">{t(ep.key)}</span>
			</li>
		{/each}
	</ul>
	<p class="muted">{t('apikeys.idHint')}</p>
	<div class="notice">
		<p><strong>{t('apikeys.calTitle')}</strong></p>
		<p>{t('apikeys.calBody')}</p>
		<p><span class="code url">{feed}</span></p>
		<p class="muted">{t('apikeys.calWarn')}</p>
	</div>
</section>

<style>
	.url { word-break: break-all; }
</style>
