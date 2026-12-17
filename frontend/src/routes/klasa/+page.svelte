<script lang="ts">
	import ClassCodeForm from '#lib/components/pupil/class/ClassCodeForm.svelte';
	import { t } from '#lib/i18n/translations.ts';

	/**
	 * Phase 23 Stage 1 (the pilot teacher's prototype: "Wejdź do swojej klasy i ucz się w swoim tempie"):
	 * the pupils' way in - the class code from the teacher. Public like `/u/...` (the root layout
	 * lets `/klasa` through without a session); phone first.
	 */
</script>

<svelte:head><title>{t('pupilClass.pageTitle')}</title></svelte:head>

<main class="page pupil-class stack">
	<header>
		<h1>{t('pupilClass.enterTitle')}</h1>
		<p class="lead">{t('pupilClass.enterLead')}</p>
	</header>
	<ClassCodeForm />
	<p class="muted small">{t('pupilClass.privacy')}</p>
</main>

<style>
	.pupil-class { max-width: 36rem; }
	header { display: grid; gap: 0.4rem; }
	header h1, header p, .small { margin: 0; }
	.small { font-size: 0.9rem; }
</style>
