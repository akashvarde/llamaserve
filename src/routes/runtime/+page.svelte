<!-- Step 1 (llama.cpp): pick folder(s) containing llama-server(.exe) or llama(.exe); choose the active one. -->
<script lang="ts">
	import { FolderPlus, RefreshCw, Trash2, CircleCheck, CircleX } from '@lucide/svelte';
	import Button from '#lib/components/common/Button.svelte';
	import Panel from '#lib/components/common/Panel.svelte';
	import FoundRuntimes from '#lib/components/FoundRuntimes.svelte';
	import { pickFolder } from '#lib/api/backend.js';
	import { app } from '#lib/stores/app.svelte.js';
	import { cn } from '#lib/utils.js';

	async function add() {
		const folder = await pickFolder('Select your llama.cpp folder');
		if (folder) await app.addRuntime(folder);
	}
</script>

<Panel
	title="llama.cpp folders"
	description="Folders with llama-server.exe (or llama.exe, run as `llama serve`), or a llama.cpp command found on this PC. Click one to make it active."
>
	{#snippet actions()}
		<Button size="sm" variant="ghost" onclick={() => app.refreshRuntimes()}>
			<RefreshCw class="size-3.5" /> Recheck
		</Button>
		<Button size="sm" onclick={add}><FolderPlus class="size-3.5" /> Add folder</Button>
	{/snippet}

	<div class="mb-3"><FoundRuntimes /></div>

	{#if app.settings.runtimes.length === 0}
		<p class="rounded-md border border-dashed px-4 py-8 text-center text-sm text-muted-foreground">
			No llama.cpp folder yet. Click <b>Add folder</b> and select the folder where you installed llama.cpp.
		</p>
	{:else}
		<ul class="space-y-2">
			{#each app.settings.runtimes as folder (folder)}
				{@const info = app.runtimeInfo[folder]}
				{@const active = app.settings.activeRuntime === folder}
				<li
					class={cn(
						'flex items-center gap-3 rounded-md border px-3 py-2.5',
						active && 'border-highlight-border bg-highlight'
					)}
				>
					{#if info?.exe}
						<CircleCheck class="size-4 shrink-0 text-success" />
					{:else}
						<CircleX class="size-4 shrink-0 text-destructive" />
					{/if}
					<button
						type="button"
						class="min-w-0 flex-1 text-left disabled:cursor-not-allowed"
						disabled={!info?.exe}
						onclick={() => app.setActiveRuntime(folder)}
					>
						<div class="truncate font-mono text-xs" title={folder}>{folder}</div>
						<div class="text-xs text-muted-foreground">
							{#if info?.exe}
								{info.kind === 'llama-serve'
									? 'llama serve (unified binary)'
									: 'llama-server'}{info.version ? ` · ${info.version}` : ''}{info.source === 'path'
									? ' · on PATH'
									: ''}
							{:else if info?.source === 'path'}
								<span class="text-destructive">this command no longer runs</span>
							{:else}
								<span class="text-destructive">no llama-server found in this folder</span>
							{/if}
						</div>
					</button>
					{#if active}
						<span
							class="rounded bg-primary px-2 py-0.5 text-xs font-medium text-primary-foreground"
						>
							Active
						</span>
					{/if}
					<Button
						size="sm"
						variant="danger"
						aria-label="Remove"
						onclick={() => app.removeRuntime(folder)}
					>
						<Trash2 class="size-3.5" />
					</Button>
				</li>
			{/each}
		</ul>
	{/if}
</Panel>
