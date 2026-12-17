<script lang="ts">
	import { t } from '#lib/i18n/translations.ts';
	import type { WorksheetContent } from '#lib/studio-types.ts';
	import TasksEditor from './TasksEditor.svelte';
	import TextField from './TextField.svelte';

	/** The worksheet: title and tasks (Phase 22: the task fields moved to TasksEditor, shared with
	 * the adapted version). */
	let { content = $bindable() }: { content: WorksheetContent } = $props();
</script>

<TextField bind:value={content.title} id="ws-title" label={t('studio.materialTitle')} />
<TasksEditor bind:tasks={content.tasks} prefix="ws" />
