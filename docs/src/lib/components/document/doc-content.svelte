<script lang="ts">
	import { onMount } from 'svelte';
	import { TableOfContents } from './toc.svelte.js';

	let { data }: { data: any } = $props();
	let contentRef: HTMLElement | undefined = $state();
	let toc = $state(TableOfContents.getInstance());

	onMount(() => toc.updateContentRef(contentRef));
</script>

<div class="prose prose-slate max-w-none dark:prose-invert" bind:this={contentRef}>
	<data.doc />
</div>
