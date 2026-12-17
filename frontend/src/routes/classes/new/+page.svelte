<script lang="ts">
	import ClassEditor from '#lib/components/class/ClassEditor.svelte';
	import { newClass } from '#lib/classes.ts';
	import { t } from '#lib/i18n/translations.ts';
</script>

<h1>{t('classes.newTitle')}</h1>
<ClassEditor initial={newClass()} />
