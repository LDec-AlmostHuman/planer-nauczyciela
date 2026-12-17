<script lang="ts">
	// Static demo only: invitation at the end of every page to get the real portal for a school.
	// Phase 16 (the pilot teacher: "kontakt nie działa, jakaś reklama się włącza"): the address is shown and
	// copied - a mailto link alone opens a mail-app promotion on Windows without a mail program,
	// and the site's own form cannot be opened directly (it lands on the AlmostCyb home page).
	import { DEMO_CONTACT, DEMO_CONTACT_EMAIL } from '#lib/demo.ts';
	import { t } from '#lib/i18n/translations.ts';

	let copied = $state(false);

	async function copy() {
		try {
			await navigator.clipboard.writeText(DEMO_CONTACT_EMAIL);
			copied = true;
		} catch {
			// No clipboard access (old browser, plain http): the address is on screen to select.
			copied = false;
		}
	}
</script>

<section class="card contact">
	<h2>{t('common.demoContactTitle')}</h2>
	<p>{t('common.demoContactBody')}</p>
	<p class="mail"><strong>{t('common.demoContactMail', { email: DEMO_CONTACT_EMAIL })}</strong></p>
	<p class="actions">
		<button type="button" class="btn" onclick={copy}>{t('common.demoContactCopy')}</button>
		<a class="btn secondary" href={`mailto:${DEMO_CONTACT_EMAIL}`}>{t('common.demoContactOpen')}</a>
	</p>
	{#if copied}<p class="notice ok" role="status">{t('common.demoContactCopied')}</p>{/if}
	<p class="muted hint">{t('common.demoContactHint')}</p>
	{#if DEMO_CONTACT}<p class="who">{DEMO_CONTACT}</p>{/if}
</section>

<style>
	.contact { background: var(--accent-soft); border-color: var(--accent); }
	.contact p { margin: 0 0 0.5rem; }
	.mail { overflow-wrap: anywhere; user-select: all; }
	.who { font-weight: 600; margin: 0; }
	.hint { font-size: 0.9rem; }
	.actions { display: flex; flex-wrap: wrap; gap: 0.5rem; }
</style>
