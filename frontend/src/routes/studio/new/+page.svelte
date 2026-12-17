<script lang="ts">
	import { onMount } from 'svelte';
	import { goto, pushState } from '$app/navigation';
	import { navigating, page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import NeedsStep from '#lib/components/studio/NeedsStep.svelte';
	import RoundFields from '#lib/components/studio/round/RoundFields.svelte';
	import StepIndicator from '#lib/components/studio/StepIndicator.svelte';
	import TopicStep from '#lib/components/studio/TopicStep.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';
	import { newDraft, stepOneReady, toDesignInput } from '#lib/studio.ts';
	import { dropDraft, keepDraft, readDraft, shouldRestore } from '#lib/studio-draft.ts';
	import { atLeast, visibleDraft } from '#lib/studio-level.ts';
	import { defaultQuestion, roundReady } from '#lib/student-round.ts';
	import type { Design } from '#lib/studio-types.ts';
	import type { ClassSummary, Reference } from '#lib/types.ts';
	import { uiLevel } from '#lib/ui-level.ts';

	// Phase 21: the teacher's saved wzór of each material comes first.
	let draft = $state(newDraft(session.me?.user.material_styles));
	/** Phase 27 (the pilot teacher: "cofnięcie kasuje wszystkie wpisane dane"): step 2 is a step of the
	 * browser's history, so its Back returns to step 1, and the draft is kept in this tab. */
	const step = $derived((page.state as { wizard?: number }).wizard === 2 && stepOneReady(draft) ? 2 : 1);
	const user = $derived(session.me?.user.id ?? '');
	let opened = $state(false);
	/** The kept draft is shown: '' - no; the lesson already made from it, or 'draft'. */
	let restored = $state('');
	let created = $state('');
	let classes = $state<ClassSummary[]>([]);
	let reference = $state<Reference | null>(null);
	let busy = $state(false);
	let locked = $state(false);
	let error = $state('');
	/** Phase 11: the default question last filled in, replaced again when the topic changes. */
	let lastDefault = $state('');

	// Phase 21: the student round is a standard-level start; hidden fields keep their defaults.
	const students = $derived(draft.start_mode === 'with_students' && atLeast(uiLevel(), 'standard'));
	/** Phase 27: the subject of the lesson - its sources come first in step 2. */
	const subject = $derived(draft.class_id === 'quick' ? draft.subject : (classes.find((c) => c.id === draft.class_id)?.subject ?? ''));
	const canCreate = $derived(!!draft.pack_scope.length && (!students || roundReady(draft.round)));

	function fail(e: unknown) {
		if (e instanceof ApiError && e.status === 423) locked = true;
		else error = errorText(e);
	}

	onMount(async () => {
		try {
			[classes, reference] = await Promise.all([
				api<ClassSummary[]>('GET', '/api/classes'),
				api<Reference>('GET', '/api/reference')
			]);
			// Phase 16: "Nowa lekcja" from a class card on the studio home preselects the class.
			const wanted = page.url.searchParams.get('class');
			// Phase 24 D: archived classes are not offered (unless the lesson is started from one).
			classes = classes.filter((c) => !c.archived || c.id === wanted);
			if (wanted && !draft.class_id && classes.some((c) => c.id === wanted)) draft.class_id = wanted;
		} catch (e) {
			fail(e);
		}
	});

	const fresh = () => newDraft(session.me?.user.material_styles);

	// How the page was opened: a link, the browser's Back, or (nothing is navigating) a full load.
	// Not `afterNavigate`: on a full load the app shows the page only after that event has passed.
	onMount(() => {
		const type = navigating.to ? navigating.type : 'enter';
		const kept = readDraft(sessionStorage, user, fresh());
		const params = page.url.searchParams;
		const back = type === 'popstate' || type === 'enter' || params.has('dane');
		if (kept && shouldRestore(kept, back, params.get('class'))) {
			draft = kept.draft;
			lastDefault = kept.lastDefault;
			created = kept.created;
			restored = kept.created || 'draft';
			asMade = JSON.stringify(kept.draft);
		}
		opened = true;
	});

	/** The draft as it was when its lesson was made; changed after that, it is a new one. */
	let asMade = '';
	$effect(() => {
		const now = JSON.stringify(draft);
		if (!opened || !user) return;
		if (now === JSON.stringify(fresh())) return;
		if (created && now !== asMade) created = '';
		keepDraft(sessionStorage, user, { draft: $state.snapshot(draft), lastDefault, created });
	});

	function startOver() {
		dropDraft(sessionStorage, user);
		draft = fresh();
		lastDefault = created = restored = asMade = '';
		if ((page.state as { wizard?: number }).wizard === 2) history.back();
	}

	function next(e: SubmitEvent) {
		e.preventDefault();
		if (!stepOneReady(draft)) return;
		error = '';
		if (students) {
			const q = draft.round.question.trim();
			if (!q || q === lastDefault) draft.round.question = defaultQuestion(draft.topic);
			lastDefault = draft.round.question;
		}
		pushState('', { wizard: 2 });
		window.scrollTo(0, 0);
	}

	/** Phase 22 (B7): the tick for a paid API key (not for pupils' rounds - they start nothing). */
	const cost = new CostGate();

	async function create(e: SubmitEvent) {
		e.preventDefault();
		await (students ? start(false) : cost.go(() => start(false)));
	}

	/** Phase 22: `chat` - "Alternatywnie": the lesson is prepared in the teacher's own chat. */
	async function start(chat: boolean): Promise<boolean> {
		busy = true;
		error = '';
		try {
			const body = { ...toDesignInput(visibleDraft(draft, uiLevel())), ...(chat ? { chat: true } : {}) };
			const design = await api<Design>('POST', '/api/studio/designs', body);
			asMade = JSON.stringify(draft);
			created = design.id;
			keepDraft(sessionStorage, user, { draft: $state.snapshot(draft), lastDefault, created });
			await goto(to(`/studio/${design.id}`));
			return true;
		} catch (err) {
			fail(err);
			return false;
		} finally {
			busy = false;
		}
	}
</script>

{#if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={session.me.user.role === 'school_admin'} />
{:else}
	<section class="card">
		<h1>{t('studio.newLesson')}</h1>
		<StepIndicator current={step} />
		{#if error}
			<div class="notice error">{error}</div>
		{/if}
		{#if restored}
			<div class="notice restored" role="status">
				<span>{t('studio.draftRestored')} {restored !== 'draft' ? t('studio.draftRestoredMade') : ''}</span>
				<button type="button" class="btn secondary" onclick={startOver} disabled={busy}>{t('studio.draftFresh')}</button>
			</div>
		{/if}
		{#if !opened}
			<p class="muted">{t('common.loading')}</p>
		{:else if step === 1}
			<form onsubmit={next}>
				<TopicStep bind:draft {classes} {reference} />
				<div class="actions">
					<button type="submit" class="btn" disabled={!stepOneReady(draft)}>{t('studio.next')}</button>
					<a class="btn secondary" href={to('/studio')}>{t('common.cancel')}</a>
				</div>
			</form>
		{:else}
			<form onsubmit={create}>
				{#if students}
					<h2>{t('round.title')}</h2>
					<p class="lead">{t('round.lead')}</p>
					<RoundFields bind:round={draft.round} idPrefix="w-round" />
				{/if}
				<NeedsStep bind:draft {subject} onfail={fail} />
				{#if !students}
					<!-- Phase 21: the assistant asks what the request leaves open before the proposal. -->
					<label class="ask">
						<input type="checkbox" bind:checked={draft.ask_questions} />
						<span>
							<strong>{t('studio.askQuestions')}</strong>
							<small class="muted">{t('studio.askQuestionsHint')}</small>
						</span>
					</label>
				{/if}
				<div class="actions">
					{#if !students}<CostConfirm gate={cost} disabled={busy} />{/if}
					<button type="submit" class="btn" disabled={busy || !canCreate || (!students && !cost.ok)}>
						{t(students ? 'round.createLink' : 'studio.createProposal')}
					</button>
					<button type="button" class="btn secondary" onclick={() => history.back()} disabled={busy}>{t('studio.back')}</button>
				</div>
				{#if !students}
					<!-- Phase 22 (the pilot teacher's prototype: "Alternatywnie: przygotuj pakiet w ChatGPT"). -->
					<div class="alt">
						<strong>{t('studio.chatAltTitle')}</strong>
						<small class="muted">{t('studio.chatAltHint')}</small>
						<button type="button" class="btn secondary" onclick={() => start(true)} disabled={busy || !canCreate}>{t('studio.chatStart')}</button>
					</div>
				{/if}
			</form>
		{/if}
	</section>
{/if}

<style>
	.actions { display: flex; gap: 0.75rem; flex-wrap: wrap; align-items: center; margin-top: 1rem; }
	.restored { margin-bottom: 1rem; display: flex; flex-wrap: wrap; gap: 0.5rem 1rem; align-items: center; justify-content: space-between; }
	.restored span { flex: 1 1 18rem; }
	.ask { display: flex; gap: 0.6rem; align-items: flex-start; margin-top: 1rem; }
	.ask input { margin-top: 0.25rem; }
	.ask span { display: grid; gap: 0.15rem; }
	.alt { display: grid; gap: 0.35rem; justify-items: start; margin-top: 1.25rem; padding-top: 1rem; border-top: 1px solid var(--border); }
</style>
