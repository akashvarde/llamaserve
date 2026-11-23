<!-- Sun/moon toggle in the header: Peach dark <-> Peach light (saved in settings). -->
<script lang="ts">
	import { Moon, Sun } from '@lucide/svelte';
	import { app } from '#lib/stores/app.svelte.js';

	let dark = $derived(app.settings.theme !== 'light');
</script>

<button
	type="button"
	class="rounded-md p-1.5 text-muted-foreground hover:bg-accent hover:text-foreground"
	title={dark ? 'Switch to Peach light' : 'Switch to Peach dark'}
	aria-label={dark ? 'Switch to light theme' : 'Switch to dark theme'}
	onclick={() => app.setTheme(dark ? 'light' : 'dark')}
>
	{#if dark}<Sun class="size-4" />{:else}<Moon class="size-4" />{/if}
</button>
