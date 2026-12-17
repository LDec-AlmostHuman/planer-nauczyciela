<script lang="ts">
	import { ApiError } from '#lib/api.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { signInPupil } from '#lib/pupil-session.svelte.ts';

	/**
	 * Phase 23 Stage 2, step H2: the pupil's sign-in - the register number and the PIN from the
	 * teacher's slip. Stage 3 (A1, 2026-12-12): taken out of "Prace domowe" so that a lesson page
	 * has the same form.
	 */
	let { code }: { code: string } = $props();

	let number = $state<number | null>(null);
	let pin = $state('');
	let busy = $state(false);
	let error = $state('');

	async function signIn(e: SubmitEvent) {
		e.preventDefault();
		if (!number || !pin.trim()) return;
		busy = true;
		error = '';
		try {
			await signInPupil(code, number, pin.trim());
			pin = '';
		} catch (err) {
			error = err instanceof ApiError && err.status === 429 ? t('pupilClass.tooMany') : errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

<form class="sign-in" onsubmit={signIn}>
	<label>
		<span>{t('homework.pupilNumber')}</span>
		<input type="number" min="1" max="60" inputmode="numeric" required bind:value={number} />
	</label>
	<label>
		<span>{t('homework.pupilPin')}</span>
		<input type="password" inputmode="numeric" maxlength="4" autocomplete="off" required bind:value={pin} />
	</label>
	<button type="submit" class="btn" disabled={busy}>{t('homework.signIn')}</button>
</form>
{#if error}<p class="err" role="alert">{error}</p>{/if}

<style>
	.sign-in { display: flex; gap: 0.6rem; align-items: end; flex-wrap: wrap; }
	.sign-in label { display: grid; gap: 0.3rem; }
	.sign-in label span { font-weight: 600; }
	/* H7 (2026-12-11): the app's field look (app.css `.field`) - without it the browser's own font and black frame showed. */
	.sign-in input { width: 8rem; font: inherit; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 8px; padding: 0.45rem 0.6rem; font-size: 1.15rem; letter-spacing: 0.1em; }
	.sign-in input:focus { outline: 2px solid var(--accent); outline-offset: 1px; }
	.err { color: var(--danger); margin: 0; }
</style>
