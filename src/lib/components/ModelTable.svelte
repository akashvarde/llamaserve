<!-- GGUF list: click a row to select it, star to favorite. Used on the Models page and in the setup guide. -->
<script lang="ts">
	import { Check, Star, X } from '@lucide/svelte';
	import type { ModelFile } from '#lib/api/types.js';
	import { app } from '#lib/stores/app.svelte.js';
	import { formatBytes } from '#lib/format.js';
	import { cn } from '#lib/utils.js';

	let { models }: { models: ModelFile[] } = $props();

	let favs = $derived(new Set(app.settings.favorites));
</script>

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
			{#each models as m (m.path)}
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
							<span class="rounded bg-warning/15 px-1.5 py-0.5 font-mono text-xs text-warning">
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
								title="No chat template in this file. Pick a .jinja file under Chat template in the Launch tab."
							>
								<X class="size-3.5" /> none
							</span>
						{:else}
							<span class="text-muted-foreground" title="Could not read the GGUF header"> ? </span>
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
