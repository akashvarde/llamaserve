<!-- Step 2: model folders (scanned recursively) + one list of GGUFs. Click to select, star to favorite. -->
<script lang="ts">
	import { FolderPlus, FolderOpen, RefreshCw, Trash2 } from '@lucide/svelte';
	import Button from '#lib/components/common/Button.svelte';
	import Panel from '#lib/components/common/Panel.svelte';
	import ModelTable from '#lib/components/ModelTable.svelte';
	import { pickFolder } from '#lib/api/backend.js';
	import { app } from '#lib/stores/app.svelte.js';
	import { cn } from '#lib/utils.js';
	import { inputClass } from '#lib/helpers.js';

	let filter = $state('');

	let shown = $derived(
		app.modelsSorted.filter((m) =>
			`${m.name} ${m.fileName}`.toLowerCase().includes(filter.trim().toLowerCase())
		)
	);

	async function addDir() {
		const dir = await pickFolder('Select a folder with .gguf models');
		if (dir) await app.addModelDir(dir);
	}
</script>

<div class="space-y-5">
	<Panel
		title="Model folders"
		description="Every folder below is scanned (with subfolders) for .gguf files."
	>
		{#snippet actions()}
			<Button size="sm" onclick={addDir}><FolderPlus class="size-3.5" /> Add folder</Button>
		{/snippet}

		{#if app.settings.modelDirs.length === 0}
			<p
				class="rounded-md border border-dashed px-4 py-6 text-center text-sm text-muted-foreground"
			>
				No folders yet. Click <b>Add folder</b> and pick where your .gguf files live.
			</p>
		{:else}
			<ul class="space-y-2">
				{#each app.settings.modelDirs as dir (dir)}
					<li class="flex items-center gap-3 rounded-md border px-3 py-2">
						<FolderOpen class="size-4 shrink-0 text-muted-foreground" />
						<span class="min-w-0 flex-1 truncate font-mono text-xs" title={dir}>{dir}</span>
						<Button
							size="sm"
							variant="danger"
							aria-label="Remove"
							onclick={() => app.removeModelDir(dir)}
						>
							<Trash2 class="size-3.5" />
						</Button>
					</li>
				{/each}
			</ul>
		{/if}
	</Panel>

	<Panel
		title="Models"
		description="Click a row to select it for running. Star to keep it at the top."
	>
		{#snippet actions()}
			<span class="text-xs text-muted-foreground">{app.models.length} found</span>
			<Button size="sm" variant="ghost" disabled={app.scanning} onclick={() => app.rescan()}>
				<RefreshCw class={cn('size-3.5', app.scanning && 'animate-spin')} /> Rescan
			</Button>
		{/snippet}

		<input class={cn(inputClass, 'mb-3')} placeholder="Filter by name…" bind:value={filter} />

		{#if shown.length === 0}
			<p class="px-4 py-6 text-center text-sm text-muted-foreground">
				{app.scanning ? 'Scanning…' : app.models.length ? 'No match.' : 'No .gguf files found yet.'}
			</p>
		{:else}
			<ModelTable models={shown} />
		{/if}
	</Panel>
</div>
