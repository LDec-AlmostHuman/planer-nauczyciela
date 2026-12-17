<script lang="ts">
	import type {
		AdaptedContent,
		AnimationContent,
		ExamplesContent,
		ExitTicketContent,
		Material,
		NoteContent,
		PresentationContent,
		QuizContent,
		ScenarioContent,
		SpreadsheetContent,
		TestContent,
		VademecumContent,
		WorksheetContent
	} from '#lib/studio-types.ts';
	import AdaptedView from './view/AdaptedView.svelte';
	import AnimationView from './view/AnimationView.svelte';
	import ExamplesView from './view/ExamplesView.svelte';
	import ExitTicketView from './view/ExitTicketView.svelte';
	import NoteView from './view/NoteView.svelte';
	import PresentationView from './view/PresentationView.svelte';
	import QuizView from './view/QuizView.svelte';
	import ScenarioView from './view/ScenarioView.svelte';
	import SpreadsheetView from './view/SpreadsheetView.svelte';
	import VademecumView from './view/VademecumView.svelte';
	import WorksheetView from './view/WorksheetView.svelte';

	/** Read-only rendering of one material, by kind. */
	let { material }: { material: Material } = $props();
</script>

<div class="material">
	{#if material.kind === 'scenario'}
		<ScenarioView content={material.content as ScenarioContent} />
	{:else if material.kind === 'presentation'}
		<PresentationView content={material.content as PresentationContent} />
	{:else if material.kind === 'worksheet'}
		<WorksheetView content={material.content as WorksheetContent} />
	{:else if material.kind === 'vademecum'}
		<VademecumView content={material.content as VademecumContent} />
	{:else if material.kind === 'animation'}
		<AnimationView content={material.content as AnimationContent} />
	{:else if material.kind === 'note'}
		<NoteView content={material.content as NoteContent} />
	{:else if material.kind === 'test'}
		<QuizView content={material.content as TestContent} kind="test" />
	{:else if material.kind === 'exit_ticket'}
		<ExitTicketView content={material.content as ExitTicketContent} />
	{:else if material.kind === 'spreadsheet'}
		<SpreadsheetView content={material.content as SpreadsheetContent} />
	{:else if material.kind === 'quiz'}
		<QuizView content={material.content as QuizContent} />
	{:else if material.kind === 'examples'}
		<ExamplesView content={material.content as ExamplesContent} />
	{:else if material.kind === 'adapted'}
		<AdaptedView content={material.content as AdaptedContent} />
	{/if}
</div>

<style>
	.material { overflow-wrap: anywhere; }
</style>
