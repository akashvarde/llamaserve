<!--
  "Found on this PC" rows: llama-server / llama commands that already run from any terminal (on PATH),
  found by running `<name> --version`. One click adds it as a runtime and makes it active.
  Shows nothing when none are found (or all are already added).
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { Sparkles } from '@lucide/svelte';
	import Button from '#lib/components/common/Button.svelte';
	import { app } from '#lib/stores/app.svelte.js';

	onMount(() => {
		void app.findInstalledRuntimes();
	});
</script>

{#if app.installedRuntimes.length}
	<div class="space-y-2 rounded-lg border border-success/40 bg-success/10 p-3">
		<div class="flex items-center gap-2 text-sm font-semibold">
			<Sparkles class="size-4 text-success" /> Found llama.cpp on this PC
		</div>
		{#each app.installedRuntimes as r (r.folder)}
			<div class="flex items-center gap-3">
				<div class="min-w-0 flex-1 text-sm">
					<span class="font-mono">{r.folder}</span>
					<span class="text-xs text-muted-foreground">
						· {r.kind === 'llama-serve' ? 'runs as llama serve' : 'llama-server'}{r.version
							? ` · ${r.version}`
							: ''} · on PATH
					</span>
				</div>
				<Button size="sm" variant="primary" onclick={() => app.useInstalledRuntime(r)}>
					Use this
				</Button>
			</div>
		{/each}
	</div>
{/if}
