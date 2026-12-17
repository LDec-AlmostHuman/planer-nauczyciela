<script lang="ts">
	// Daily reminder from 14 days before expiry (dismissible until tomorrow); big friendly
	// warning from 3 days before (not dismissible). Shown to admins and all teachers.
	import { fmtDate, t } from '#lib/i18n/translations.ts';
	import type { LicenceView } from '#lib/types.ts';

	let { licence }: { licence: LicenceView } = $props();

	const key = $derived(`licence-reminder-${licence.today}`);
	let dismissed = $state(false);

	$effect(() => {
		try {
			dismissed = localStorage.getItem(key) === '1';
		} catch {
			dismissed = false;
		}
	});

	function dismiss() {
		dismissed = true;
		try {
			localStorage.setItem(key, '1');
		} catch {
			// Storage unavailable - the reminder simply comes back on reload.
		}
	}

	const date = $derived(fmtDate(licence.covered_until));
</script>

{#if licence.state === 'final_warning'}
	<div class="notice warn big" role="alert">
		<h2>
			{licence.days_left === 0 ? t('licence.warnFinalToday') : t('licence.warnFinalTitle', { date })}
		</h2>
		<p>{t('licence.warnFinalBody')}</p>
	</div>
{:else if licence.state === 'warning' && !dismissed}
	<div class="notice warn row" role="status">
		<span>{t('licence.warnDaily', { date, days: licence.days_left ?? 0 })}</span>
		<button class="btn secondary" onclick={dismiss}>{t('licence.dismissToday')}</button>
	</div>
{/if}

<style>
	.big { padding: 1.25rem 1.5rem; border-width: 2px; }
	.big p { margin: 0; }
	.row { display: flex; align-items: center; justify-content: space-between; gap: 1rem; flex-wrap: wrap; }
</style>
