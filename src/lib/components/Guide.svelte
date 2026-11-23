<!-- Dismissable "how it works" panel above the steps. Re-open via the link next to the section title. -->
<script lang="ts">
	import { X, Lightbulb } from '@lucide/svelte';
	import { openUrl } from '@tauri-apps/plugin-opener';
	import { app } from '#lib/stores/app.svelte.js';

	const LLAMA_CPP_URL = 'https://github.com/ggml-org/llama.cpp/releases';

	async function openLlamaCpp(e: MouseEvent) {
		e.preventDefault();
		try {
			await openUrl(LLAMA_CPP_URL);
		} catch (err) {
			console.error('could not open browser:', err);
		}
	}
</script>

<aside class="relative rounded-lg border border-highlight-border bg-highlight p-4 pr-10 text-sm">
	<button
		type="button"
		class="absolute top-3 right-3 rounded p-1 text-muted-foreground hover:bg-accent hover:text-foreground"
		aria-label="Dismiss guide"
		onclick={() => app.dismissGuide()}
	>
		<X class="size-4" />
	</button>
	<div class="mb-2 flex items-center gap-2 font-semibold">
		<Lightbulb class="size-4 text-primary" /> How it works
	</div>
	<ol class="space-y-1.5 text-muted-foreground">
		<li>
			<b class="text-foreground">1 · Runtime:</b> select the folder with your llama.cpp files. Don't
			have llama.cpp? Download it from
			<a
				href={LLAMA_CPP_URL}
				class="text-primary underline-offset-2 hover:underline"
				onclick={openLlamaCpp}
			>
				github.com/ggml-org/llama.cpp
			</a> (Releases).
		</li>
		<li>
			<b class="text-foreground">2 · Models:</b> you can use any local model in GGUF format (more formats
			coming soon). Select the folder that contains your .gguf files and llamaserve scans it automatically.
			You can add more folders anytime.
		</li>
		<li>
			<b class="text-foreground">3 · Server:</b> pick a port and any additional args, choose the
			model and launch settings, then press <b>Start</b>. You can create presets for multiple models
			easily. Watch the console for live logs.
		</li>
	</ol>
	<p class="mt-2 text-xs text-muted-foreground">
		Need more help? Reach out to <span class="font-medium text-foreground select-all">
			akashvarde2@gmail.com
		</span>
	</p>
</aside>
