<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api.ts';
	import LockedNotice from '#lib/components/LockedNotice.svelte';
	import ChatPanel from '#lib/components/studio/chat/ChatPanel.svelte';
	import CostConfirm from '#lib/components/ai/CostConfirm.svelte';
	import { CostGate } from '#lib/cost.svelte.ts';
	import ChecksPanel from '#lib/components/studio/checks/ChecksPanel.svelte';
	import ImpactPanel from '#lib/components/studio/impact/ImpactPanel.svelte';
	import DesignProgress from '#lib/components/studio/DesignProgress.svelte';
	import FinalPackage from '#lib/components/studio/FinalPackage.svelte';
	import MaterialsTabs from '#lib/components/studio/MaterialsTabs.svelte';
	import ProposalPanel from '#lib/components/studio/ProposalPanel.svelte';
	import ProposalView from '#lib/components/studio/ProposalView.svelte';
	import QuestionsPanel from '#lib/components/studio/QuestionsPanel.svelte';
	import RoundPanel from '#lib/components/studio/round/RoundPanel.svelte';
	import StudentVoice from '#lib/components/studio/round/StudentVoice.svelte';
	import StepIndicator from '#lib/components/studio/StepIndicator.svelte';
	import VariantPicker from '#lib/components/studio/VariantPicker.svelte';
	import { STATIC_DEMO } from '#lib/demo.ts';
	import { errorText } from '#lib/errors.ts';
	import { t } from '#lib/i18n/translations.ts';
	import { to } from '#lib/paths.ts';
	import { session } from '#lib/session.svelte.ts';
	import { classNames, isBusy, label, newDraft } from '#lib/studio.ts';
	import { waitingJobs } from '#lib/studio-chat.ts';
	import { hasChanges, proposalChanges } from '#lib/studio-changes.ts';
	import { readDraft } from '#lib/studio-draft.ts';
	import { withPackDefaults } from '#lib/studio-pack.ts';
	import { ROUND_POLL_MS } from '#lib/student-round.ts';
	import type { Design, Material, Proposal, TweakKind } from '#lib/studio-types.ts';

	const id = $derived(page.params.id ?? '');
	let design = $state<Design | null>(null);
	let names = $state<Record<string, string>>({});
	let locked = $state(false);
	let error = $state('');
	let busy = $state(false);

	const generating = $derived(isBusy(design));
	const ready = $derived(design?.status === 'approved' || design?.status === 'materials_ready');
	/** Phase 11: the students' round is open (or closed but not yet turned into a proposal). */
	const collecting = $derived(design?.status === 'collecting');
	/** Phase 22: jobs wait for the answer from the teacher's own chat. */
	const chatWaiting = $derived(waitingJobs(design).length > 0);
	/** Phase 22: jobs still queued for the AI assistant could go to the teacher's chat instead. */
	const canSwitch = $derived(!!design && !design.via_chat && design.jobs.some((j) => j.status === 'queued'));
	// Phase 22 (B7): "Spróbuj ponownie" - with a paid API key, after the tick.
	const cost = new CostGate();

	function fail(e: unknown) {
		if (e instanceof ApiError && e.status === 423) locked = true;
		else error = errorText(e);
	}

	async function load() {
		try {
			design = withPackDefaults(await api<Design>('GET', `/api/studio/designs/${id}`));
		} catch (e) {
			fail(e);
		}
	}

	/** Phase 27 (the pilot teacher: "poprosiłem o poprawkę … nic się nie zmieniło"): the last change asked for
	 * and the proposal before it; the note stays in its field until something changed. */
	let note = $state('');
	let asked = $state<{ note: string; before: Proposal } | null>(null);
	const changes = $derived(
		asked && design?.proposal && !generating && !chatWaiting && !design.jobs.some((j) => j.stage === 'proposal' && j.status === 'failed')
			? { note: asked.note, diff: proposalChanges(asked.before, design.proposal) }
			: null
	);
	$effect(() => {
		if (changes && hasChanges(changes.diff) && note === changes.note) note = '';
	});

	async function tweak(kind: TweakKind, words?: string): Promise<boolean> {
		const before = design?.proposal ? ($state.snapshot(design.proposal) as Proposal) : null;
		const ok = await run('POST', '/tweak', words ? { kind, note: words } : { kind });
		if (ok && before) asked = { note: words ?? label('tweak', kind), before };
		return ok;
	}

	/** Phase 27: the wizard still has this lesson's data (this tab, this user). */
	let fromWizard = $state(false);

	onMount(async () => {
		fromWizard = readDraft(sessionStorage, session.me?.user.id ?? '', newDraft())?.created === id;
		classNames().then((n) => (names = n));
		await load();
	});

	// Poll every 2 s while jobs wait or run; the cleanup stops it when done or on destroy.
	$effect(() => {
		if (!generating) return;
		const timer = setInterval(load, 2000);
		return () => clearInterval(timer);
	});

	// Phase 11: refresh the live summary of the students' answers every 5 s while collecting.
	$effect(() => {
		if (!collecting) return;
		const timer = setInterval(load, ROUND_POLL_MS);
		return () => clearInterval(timer);
	});

	/** Run an action returning the updated design; returns false on failure. */
	async function run(method: string, path: string, body?: unknown): Promise<boolean> {
		busy = true;
		error = '';
		try {
			design = withPackDefaults(await api<Design>(method, `/api/studio/designs/${id}${path}`, body));
			return true;
		} catch (e) {
			fail(e);
			return false;
		} finally {
			busy = false;
		}
	}

	/**
	 * A material changed. `reload` (edit, undo, restore) fetches the design again for the impacts
	 * stored on it, and scrolls to the impact panel when the change may need fixes elsewhere.
	 */
	async function replaceMaterial(m: Material, reload = false) {
		if (design) design.materials = design.materials.map((x) => (x.kind === m.kind ? m : x));
		if (!reload) return;
		await load();
		if (!design?.impacts.length) return;
		await tick();
		document.getElementById('studio-impacts')?.scrollIntoView({ behavior: 'smooth', block: 'center' });
	}

	async function remove() {
		if (!design || !confirm(t('studio.confirmDelete', { topic: design.topic }))) return;
		busy = true;
		try {
			await api('DELETE', `/api/studio/designs/${id}`);
			await goto(to('/studio'));
		} catch (e) {
			fail(e);
		} finally {
			busy = false;
		}
	}
</script>

{#if locked && session.me?.licence}
	<LockedNotice licence={session.me.licence} isAdmin={session.me.user.role === 'school_admin'} />
{:else if !design}
	{#if error}
		<div class="notice error">{error}</div>
		<a href={to('/studio')}>{t('studio.backToList')}</a>
	{:else}
		<p class="muted">{t('common.loading')}</p>
	{/if}
{:else}
	<section class="card">
		<div class="back">
			<a class="muted" href={to('/studio')}>{t('studio.backToList')}</a>
			{#if fromWizard}<a class="muted" href={to('/studio/new?dane=1')}>{t('studio.backToData')}</a>{/if}
		</div>
		<h1>{design.proposal?.title || design.topic}</h1>
		<p class="meta">
			<span class="muted">{(design.class_id && names[design.class_id]) || t('studio.quickLesson')}</span>
			<span class="muted">{t('studio.minutes', { n: design.duration })}</span>
			<!-- Phase 20 (the pilot teacher chose "odwrócona klasa" and saw it nowhere): the lesson form. -->
			{#if design.proposal?.form}<span class="muted">{t('studio.formShown', { form: label('form', design.proposal.form) })}</span>{/if}
			<span class="badge">{label('status', design.status)}</span>
		</p>
		<StepIndicator current={collecting ? 2 : ready ? 4 : 3} />
		{#if error}
			<div class="notice error">{error}</div>
		{/if}
		{#if generating || design.jobs.some((j) => j.status === 'failed')}
			<DesignProgress jobs={design.jobs} ahead={design.ahead ?? []} {busy} onstop={STATIC_DEMO ? undefined : () => run('POST', '/stop')} />
		{/if}
		{#if canSwitch && !STATIC_DEMO}
			<div class="switch">
				<small class="muted">{t('studio.chatSwitchHint')}</small>
				<button type="button" class="btn secondary" onclick={() => run('POST', '/chat/mode', { chat: true })} disabled={busy}>{t('studio.chatSwitch')}</button>
			</div>
		{/if}
		{#if design.status === 'draft' && !generating && !chatWaiting}
			<div class="notice warn">
				<p>{t(design.jobs.some((j) => j.status === 'failed') ? 'studio.draftFailed' : 'studio.draftStopped')}</p>
				<div class="again">
					<CostConfirm gate={cost} disabled={busy} />
					<button type="button" class="btn" onclick={() => cost.go(() => run('POST', '/retry'))} disabled={busy || !cost.ok}>
						{t('studio.retry')}
					</button>
				</div>
			</div>
		{/if}
	</section>

	{#if chatWaiting}
		<ChatPanel {design} {busy} {run} onpasted={load} />
	{/if}

	{#if collecting && design.round}
		<RoundPanel designId={design.id} round={design.round} {busy} {run} />
	{:else if design.status === 'questions' && design.clarifications?.length && !generating}
		<QuestionsPanel questions={design.clarifications} {busy} {run} />
	{:else if design.status === 'proposed' && !generating}
		{#if design.variants.length > 1}
			{#if design.student_input}
				<section class="card"><StudentVoice input={design.student_input} /></section>
			{/if}
			<VariantPicker variants={design.variants} {busy} onchoose={(i) => run('POST', '/choose', { variant: i })} />
		{:else if design.proposal}
			{#key design.proposal}
				<ProposalPanel
					designId={design.id}
					proposal={design.proposal}
					duration={design.duration}
					voice={design.student_input}
					{busy}
					{run}
					bind:note
					{changes}
					ontweak={tweak}
					onfail={fail}
				/>
			{/key}
		{/if}
	{:else if ready && design.proposal}
		<details class="card">
			<summary>{t('studio.proposalSummary')}</summary>
			<ProposalView proposal={design.proposal} duration={design.duration} voice={design.student_input} />
		</details>
		{#if design.impacts.length}
			<ImpactPanel {design} disabled={busy || generating} {run} />
		{/if}
		<MaterialsTabs {design} {generating} {busy} {run} onsaved={replaceMaterial} onfail={fail} />
		{#if design.materials.length && !STATIC_DEMO}
			<FinalPackage {design} {generating} {busy} {run} />
		{/if}
		{#if design.materials.length && !STATIC_DEMO}
			<ChecksPanel {design} {generating} disabled={busy || generating} {run} onfail={fail} />
		{/if}
	{/if}

	<div class="danger">
		<button type="button" class="btn secondary" onclick={remove} disabled={busy}>{t('studio.delete')}</button>
	</div>
{/if}

<style>
	h1 { margin-top: 0.5rem; overflow-wrap: anywhere; }
	.back { display: flex; flex-wrap: wrap; gap: 0.3rem 1.25rem; }
	.meta { display: flex; gap: 0.5rem 1rem; flex-wrap: wrap; align-items: center; }
	summary { cursor: pointer; font-weight: 600; }
	.danger { display: flex; justify-content: flex-end; }
	.switch { display: flex; gap: 0.6rem; flex-wrap: wrap; align-items: center; margin-top: 0.5rem; }
	.again { display: flex; gap: 0.6rem 0.75rem; flex-wrap: wrap; align-items: center; }
</style>
