<!-- What every page of both sites has. -->
<script lang="ts">
	import '../../app.css';
	import favicon from '$lib/favicon.png';
	import { ModeWatcher } from 'mode-watcher';
	import { Toaster } from '$lib/components/ui/sonner';

	let { children } = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

<Toaster />
<ModeWatcher />
<div class="h-dvh">
	{@render children()}
</div>
