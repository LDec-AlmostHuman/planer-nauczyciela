<script lang="ts">
	import { api } from '#lib/api.ts';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { t, type TKey } from '#lib/i18n/translations.ts';
	import { replaceLesson } from '#lib/plan.svelte.ts';
	import { LESSON_STATUSES, type Lesson, type LessonStatus } from '#lib/types.ts';

	/** Phase 10: planned / taught / needs revisiting, with an optional note. Read-only in the demo. */
	let { lesson, onfail }: { lesson: Lesson; onfail: (e: unknown) => void } = $props();

	const current = $derived<LessonStatus>(lesson.status ?? 'planned');
	const label = (s: LessonStatus) => t(`plan.status_${s}` as TKey);
	const fid = $derived(`status-${lesson.id}`);

	let busy = $state(false);
	let noteOpen = $state(false);
	let note = $state('');

	async function save(status: LessonStatus, text: string | null) {
		busy = true;
		try {
			replaceLesson(await api<Lesson>('PUT', `/api/lessons/${lesson.id}/status`, { status, note: text }));
			noteOpen = false;
		} catch (e) {
			onfail(e);
		} finally {
			busy = false;
		}
	}

	function openNote() {
		note = lesson.status_note ?? '';
		noteOpen = true;
	}

	function saveNote(e: SubmitEvent) {
		e.preventDefault();
		save(current, note.trim() || null);
	}
</script>

{#if STATIC_DEMO}
	<p class="row"><span class="badge">{label(current)}</span></p>
{:else}
	<div class="row" role="group" aria-label={t('plan.statusLabel')}>
		{#each LESSON_STATUSES as s (s)}
			<button
				type="button"
				class={s === current ? 'btn' : 'btn secondary'}
				aria-pressed={s === current}
				disabled={busy}
				onclick={() => s !== current && save(s, lesson.status_note)}
			>
				{label(s)}
			</button>
		{/each}
		{#if !noteOpen}
			<button type="button" class="btn secondary" onclick={openNote} disabled={busy}>
				{lesson.status_note ? t('plan.editNote') : t('plan.addNote')}
			</button>
		{/if}
	</div>
{/if}
{#if noteOpen}
	<form class="field" onsubmit={saveNote}>
		<label for="{fid}-note">{t('plan.note')}</label>
		<input id="{fid}-note" bind:value={note} maxlength="500" />
		<div class="row">
			<button type="submit" class="btn" disabled={busy}>{t('plan.saveNote')}</button>
			<button type="button" class="btn secondary" onclick={() => (noteOpen = false)} disabled={busy}>{t('common.cancel')}</button>
		</div>
	</form>
{:else if lesson.status_note}
	<p class="muted">{t('plan.note')}: {lesson.status_note}</p>
{/if}

<style>
	.row { display: flex; flex-wrap: wrap; gap: 0.4rem; margin: 0 0 0.4rem; }
	.row .btn { padding: 0.2rem 0.7rem; font-size: 0.85rem; }
	form { margin: 0 0 0.5rem; }
	p { margin: 0 0 0.35rem; }
</style>
