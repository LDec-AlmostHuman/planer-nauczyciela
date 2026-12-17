<script lang="ts">
	import ClassEditor from '$lib/components/class/ClassEditor.svelte';
	import { newClass } from '$lib/classes';
	import { t } from '$lib/i18n/translations';
</script>

<h1>{t('classes.newTitle')}</h1>
<ClassEditor initial={newClass()} />
