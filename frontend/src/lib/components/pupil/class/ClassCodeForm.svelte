<script lang="ts">
	import { goto } from '$app/navigation';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { normalizeCode } from '#lib/pupil-class.ts';

	/** Phase 23 Stage 1 ("Wejdź do swojej klasy"): the class code, typed in any case, with or
	 * without the dash; only a well-formed code goes to the server. */
	let { initial = '' }: { initial?: string } = $props();
	let typed = $state('');
	let invalid = $state(false);
	$effect.pre(() => {
		typed = initial;
	});

	function enter(e: SubmitEvent) {
		e.preventDefault();
		const code = normalizeCode(typed);
		invalid = !code;
		if (code) goto(to(`/klasa/${code}`));
	}
</script>

<form class="card code" onsubmit={enter} novalidate>
	<label for="class-code">{t('pupilClass.codeLabel')}</label>
	<div class="row">
		<input
			id="class-code"
			bind:value={typed}
			placeholder={t('pupilClass.codePlaceholder')}
			autocomplete="off"
			autocapitalize="characters"
			spellcheck="false"
			maxlength="12"
			aria-invalid={invalid}
			aria-describedby={invalid ? 'class-code-err' : undefined}
		/>
		<button type="submit" class="btn">{t('pupilClass.enter')}</button>
	</div>
	{#if invalid}<p id="class-code-err" class="err" role="alert">{t('pupilClass.codeInvalid')}</p>{/if}
</form>

<style>
	.code { display: grid; gap: 0.5rem; }
	label { font-weight: 600; }
	.row { display: flex; gap: 0.6rem; flex-wrap: wrap; }
	input { flex: 1 1 10rem; font-size: 1.3rem; letter-spacing: 0.08em; text-transform: uppercase; padding: 0.55rem 0.75rem; }
	.err { margin: 0; color: var(--danger); }
</style>
