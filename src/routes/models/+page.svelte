<!-- Step 2: model folders (scanned recursively) + one list of GGUFs. Click to select, star to favorite. -->
<script lang="ts">
	import { Check, FolderPlus, FolderOpen, RefreshCw, Star, Trash2, X } from '@lucide/svelte';
	import Button from '#lib/components/common/Button.svelte';
	import Panel from '#lib/components/common/Panel.svelte';
	import { pickFolder } from '#lib/api/backend.js';
	import { app } from '#lib/stores/app.svelte.js';
	import { formatBytes } from '#lib/format.js';
	import { cn } from '#lib/utils.js';
	import { inputClass } from '#lib/helpers.js';

	let filter = $state('');

	let favs = $derived(new Set(app.settings.favorites));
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
			<div class="overflow-hidden rounded-md border">
				<table class="w-full text-sm">
					<thead class="bg-muted text-xs text-muted-foreground">
						<tr>
							<th class="w-10 py-2"></th>
							<th class="py-2 text-left font-medium">Model</th>
							<th class="w-32 py-2 text-left font-medium">Quant</th>
							<th
								class="w-28 py-2 text-left font-medium"
								title="Chat template embedded in the GGUF. Without one, chat needs --chat-template."
							>
								Template
							</th>
							<th class="w-24 py-2 pr-4 text-right font-medium">Size</th>
						</tr>
					</thead>
					<tbody>
						{#each shown as m (m.path)}
							{@const selected = app.settings.selectedModel === m.path}
							<tr
								class={cn(
									'cursor-pointer border-t hover:bg-accent',
									selected && 'bg-highlight hover:bg-highlight'
								)}
								onclick={() => app.selectModel(m.path)}
							>
								<td class="py-2 text-center">
									<button
										type="button"
										aria-label={favs.has(m.path) ? 'Unfavorite' : 'Favorite'}
										class="rounded p-1 hover:bg-accent"
										onclick={(e) => {
											e.stopPropagation();
											app.toggleFavorite(m.path);
										}}
									>
										<Star
											class={cn(
												'size-4',
												favs.has(m.path) ? 'fill-warning text-warning' : 'text-muted-foreground'
											)}
										/>
									</button>
								</td>
								<td class="py-2">
									<div class={cn('font-medium', selected && 'text-primary')}>{m.name}</div>
									<div class="truncate font-mono text-xs text-muted-foreground" title={m.path}>
										{m.fileName}
									</div>
								</td>
								<td class="py-2">
									{#if m.quant}
										<span
											class="rounded bg-warning/15 px-1.5 py-0.5 font-mono text-xs text-warning"
										>
											{m.quant}
										</span>
									{:else}
										<span class="text-xs text-muted-foreground">—</span>
									{/if}
								</td>
								<td class="py-2 text-xs">
									{#if m.chatTemplate === true}
										<span class="inline-flex items-center gap-1 text-success">
											<Check class="size-3.5" /> yes
										</span>
									{:else if m.chatTemplate === false}
										<span
											class="inline-flex items-center gap-1 text-warning"
											title="No chat template in this file. Add --chat-template or --chat-template-file in Extra args."
										>
											<X class="size-3.5" /> none
										</span>
									{:else}
										<span class="text-muted-foreground" title="Could not read the GGUF header">
											?
										</span>
									{/if}
								</td>
								<td class="py-2 pr-4 text-right font-mono text-xs">
									{formatBytes(m.sizeBytes) ?? '—'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	</Panel>
</div>
