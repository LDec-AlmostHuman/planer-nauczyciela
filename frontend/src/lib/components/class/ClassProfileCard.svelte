<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '#lib/api.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { PROFILE_KINDS } from '#lib/class-profile.ts';
	import { EQUIPMENT, label } from '#lib/studio.ts';
	import type { ClassProfile, Equipment } from '#lib/studio-types.ts';
	import CodeOrOwn from '../CodeOrOwn.svelte';

	/** Anonymous class profile used by the lesson studio: no names, only numbers, equipment and needs. */
	let {
		classId,
		profile,
		onfail
	}: { classId: string; profile: ClassProfile | null | undefined; onfail: (e: unknown) => void } = $props();

	const start = untrack(() => profile);
	let students = $state<number | null>(start?.students_count ?? null);
	let minutes = $state<number | null>(start?.lesson_minutes ?? 45);
	let equipment = $state<Equipment[]>([...(start?.equipment ?? [])]);
	let needs = $state(start?.needs_note ?? '');
	// Phase 16 (the pilot teacher): class profile, extended scope, homework (off by default).
	let kind = $state(start?.profile_kind ?? '');
	let extended = $state(start?.extended ?? false);
	let homework = $state(start?.homework ?? false);
	let busy = $state(false);
	let saved = $state(false);

	const whole = (v: number | null) => (v && v > 0 ? Math.floor(v) : null);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		saved = false;
		try {
			await api<ClassProfile>('PUT', `/api/classes/${classId}/profile`, {
				students_count: whole(students),
				lesson_minutes: whole(minutes),
				equipment,
				needs_note: needs.trim() || null,
				profile_kind: kind.trim() || null,
				extended,
				homework
			});
			saved = true;
		} catch (err) {
			onfail(err);
		} finally {
			busy = false;
		}
	}
</script>

<section class="card">
	<h2>{t('studio.profileTitle')}</h2>
	<p class="lead">{t('studio.profileLead')}</p>
	<form onsubmit={save}>
		<div class="field">
			<label for="cp-kind">{t('studio.profileKind')}</label>
			<!-- Phase 24 B: "inna (wpisz)" - a profile the list does not have. -->
			<CodeOrOwn
				bind:value={kind}
				codes={PROFILE_KINDS}
				label={(k) => label('profile', k)}
				id="cp-kind"
				noneLabel={t('studio.profileKindNone')}
				ownLabel={t('studio.profileOwn')}
				ownPlaceholder={t('studio.profileOwnPlaceholder')}
				max={80}
			/>
			<span class="muted">{t('studio.profileKindHint')}</span>
		</div>
		<div class="boxes options">
			<label class="check"><input type="checkbox" bind:checked={extended} /> {t('studio.profileExtended')}</label>
			<label class="check"><input type="checkbox" bind:checked={homework} /> {t('studio.profileHomework')}</label>
		</div>
		<div class="grid">
			<div class="field">
				<label for="cp-count">{t('studio.studentsCount')}</label>
				<input id="cp-count" type="number" min="1" max="60" bind:value={students} />
			</div>
			<div class="field">
				<label for="cp-min">{t('studio.lessonMinutes')}</label>
				<input id="cp-min" type="number" min="10" max="180" bind:value={minutes} />
			</div>
		</div>
		<fieldset>
			<legend>{t('studio.equipment')}</legend>
			<div class="boxes">
				{#each EQUIPMENT as eq (eq)}
					<label class="check">
						<input type="checkbox" value={eq} bind:group={equipment} />
						{label('eq', eq)}
					</label>
				{/each}
			</div>
		</fieldset>
		<div class="field">
			<label for="cp-needs">{t('studio.needsNote')}</label>
			<textarea id="cp-needs" bind:value={needs} maxlength="500" placeholder={t('studio.needsPlaceholder')}></textarea>
			<span class="muted">{t('studio.needsHint')}</span>
		</div>
		{#if saved}<p class="notice ok">{t('studio.profileSaved')}</p>{/if}
		<button type="submit" class="btn" disabled={busy}>{t('studio.profileSave')}</button>
	</form>
</section>

<style>
	.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 0 1rem; }
	fieldset { border: none; padding: 0; margin: 0 0 0.9rem; min-width: 0; }
	legend { font-size: 0.9rem; color: var(--muted); padding: 0; margin-bottom: 0.3rem; }
	.boxes { display: flex; flex-wrap: wrap; gap: 0.35rem 1.25rem; }
	.check { display: flex; gap: 0.4rem; align-items: center; }
	.options { margin-bottom: 0.9rem; }
</style>
