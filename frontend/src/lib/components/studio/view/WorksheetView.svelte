<script lang="ts">
	import type { WorksheetContent } from '#lib/studio-types.ts';
	import TaskList from './TaskList.svelte';

	/** The worksheet: its tasks by part (Phase 22) or by kind (older worksheets). */
	let { content }: { content: WorksheetContent } = $props();
</script>

<h4 class="title">{content.title}</h4>
<TaskList kind="worksheet" tasks={content.tasks} />

<style>
	.title { font-size: 1.05rem; margin: 0 0 0.5rem; }
</style>
