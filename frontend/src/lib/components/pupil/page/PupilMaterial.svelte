<script lang="ts">
	import type {
		AdaptedContent,
		AnimationContent,
		ExamplesContent,
		ExitTicketContent,
		Material,
		NoteContent,
		PresentationContent,
		SpreadsheetContent,
		VademecumContent,
		WorksheetContent
	} from '#lib/studio-types.ts';
	import PupilAdapted from './PupilAdapted.svelte';
	import PupilAnimation from './PupilAnimation.svelte';
	import PupilExamples from './PupilExamples.svelte';
	import PupilNote from './PupilNote.svelte';
	import PupilReview from './PupilReview.svelte';
	import PupilSheet from './PupilSheet.svelte';
	import PupilSlides from './PupilSlides.svelte';
	import PupilTasks from './PupilTasks.svelte';
	import PupilVademecum from './PupilVademecum.svelte';

	/** Phase 22 (D2): one pupils' material, by kind. Teacher-only kinds (scenario, answer key,
	 * quiz, test) have no view here at all. Phase 23: `online` - on the pupils' page of the class
	 * (the review's checklist and check question move to "Sprawdź, co potrafisz");
	 * `stepByStep` - the pupil's "Instrukcje krok po kroku" (the steps of every task). */
	let {
		material,
		online = false,
		stepByStep = false
	}: { material: Pick<Material, 'kind' | 'content'>; online?: boolean; stepByStep?: boolean } = $props();
	const note = $derived(material.content as NoteContent);
	const sheet = $derived(material.content as WorksheetContent);
</script>

{#if material.kind === 'note'}
	<PupilNote title={note.title} sections={note.sections} terms={note.terms} remember={note.remember} />
{:else if material.kind === 'vademecum'}
	<PupilVademecum content={material.content as VademecumContent} />
{:else if material.kind === 'examples'}
	<PupilExamples content={material.content as ExamplesContent} />
{:else if material.kind === 'worksheet'}
	<PupilTasks title={sheet.title} tasks={sheet.tasks} {stepByStep} />
{:else if material.kind === 'presentation'}
	<PupilSlides content={material.content as PresentationContent} />
{:else if material.kind === 'exit_ticket'}
	<PupilReview content={material.content as ExitTicketContent} {online} />
{:else if material.kind === 'spreadsheet'}
	<PupilSheet content={material.content as SpreadsheetContent} />
{:else if material.kind === 'animation'}
	<PupilAnimation content={material.content as AnimationContent} />
{:else if material.kind === 'adapted'}
	<PupilAdapted content={material.content as AdaptedContent} {stepByStep} />
{/if}
