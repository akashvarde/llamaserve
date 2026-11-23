<!--
  Collapsible server settings at the top of the Server page.
  Host / port / extra server args apply to every launch, unlike the per-preset launch settings.
-->
<script lang="ts">
	import { ChevronDown, ChevronUp } from '@lucide/svelte';
	import Button from '#lib/components/common/Button.svelte';
	import { app } from '#lib/stores/app.svelte.js';
	import { inputClass } from '#lib/helpers.js';

	let open = $state(false);
	const save = () => app.save();
</script>

<section class="rounded-lg border bg-card p-4 text-card-foreground">
	<div class="flex items-center gap-3">
		<h2 class="text-base font-semibold">Server</h2>
		<span class="text-xs text-muted-foreground">applies to all presets</span>
		{#if !open}
			<span class="font-mono text-sm">{app.settings.server.host}:{app.settings.server.port}</span>
			{#if app.settings.server.extraArgs.trim()}
				<span class="truncate font-mono text-xs text-muted-foreground">
					{app.settings.server.extraArgs}
				</span>
			{/if}
		{/if}
		<Button size="sm" class="ml-auto" onclick={() => (open = !open)}>
			{#if open}Done <ChevronUp class="size-3.5" />{:else}Edit <ChevronDown class="size-3.5" />{/if}
		</Button>
	</div>

	{#if open}
		<div class="mt-4 grid grid-cols-2 gap-4">
			<label class="space-y-1.5">
				<span class="text-xs font-medium text-muted-foreground uppercase">Host</span>
				<input
					class={inputClass}
					bind:value={app.settings.server.host}
					oninput={save}
					placeholder="127.0.0.1"
				/>
				<span class="block text-xs text-muted-foreground">
					127.0.0.1 = this PC only. 0.0.0.0 = reachable on your network.
				</span>
			</label>
			<label class="space-y-1.5">
				<span class="text-xs font-medium text-muted-foreground uppercase">Port</span>
				<input
					class={inputClass}
					type="number"
					min="1"
					max="65535"
					bind:value={app.settings.server.port}
					oninput={save}
					placeholder="8080"
				/>
				<span class="block text-xs text-muted-foreground">
					Default 8080. API at http://host:port/v1
				</span>
			</label>
			<label class="col-span-2 flex items-center gap-2 text-sm">
				<input
					type="checkbox"
					class="size-4 accent-primary"
					checked={!app.settings.noAutoOpenChat}
					onchange={(e) => {
						app.settings.noAutoOpenChat = !e.currentTarget.checked;
						save();
					}}
				/>
				Open the built-in chat in my browser when the server is ready
			</label>
			<label class="col-span-2 space-y-1.5">
				<span class="text-xs font-medium text-muted-foreground uppercase">Extra server args</span>
				<textarea
					class="{inputClass} min-h-20 font-mono"
					bind:value={app.settings.server.extraArgs}
					oninput={save}
					placeholder="e.g. --api-key mysecret --parallel 2"></textarea>
				<span class="block text-xs text-muted-foreground">
					Passed as-is to llama-server on every launch. Use "double quotes" for values with spaces.
				</span>
			</label>
		</div>
	{/if}
</section>
