<script lang="ts">
	import Site from '$lib/components/site.svelte';

	let { children } = $props();
</script>

<Site>{@render children()}</Site>
