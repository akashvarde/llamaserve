<!--
  "Last launched" section (layout, between System info and the 3 steps): the last launch that reached Ready.
  Click the bar = load those settings and open the Launch tab. Start = same, then launch. While running: Stop.
-->
<script lang="ts">
	import { History, LoaderCircle, Play, Square } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/common/Button.svelte';
	import { app } from '#lib/stores/app.svelte.js';
	import { baseName } from '#lib/helpers.js';

	let last = $derived(app.settings.lastLaunch);
	let phase = $derived(app.server.phase);
	let running = $derived(app.serverRunning);
	let loadingModel = $derived(phase === 'starting' || phase === 'loading');

	// Both go to the Launch tab, so people see where the other settings and the logs live.
	const launchTab = resolve('/server');
	async function load() {
		app.loadLastLaunch();
		await goto(launchTab);
	}
	async function start() {
		await goto(launchTab);
		await app.startLastLaunch();
	}
</script>

{#if last}
	<div
		class="flex items-center gap-3 rounded-lg border border-success/40 bg-success/10 px-3 py-2.5"
	>
		<button
			type="button"
			class="flex min-w-0 flex-1 items-center gap-3 text-left"
			title="Open these settings in the Launch tab"
			onclick={load}
		>
			<History class="size-5 shrink-0 text-success" />
			<div class="min-w-0">
				{#if phase === 'ready'}
					<div class="text-xs text-success">Running · port {app.server.port}</div>
				{:else if loadingModel}
					<div class="text-xs text-warning">Starting…</div>
				{/if}
				<div class="truncate text-sm font-semibold">{last.name}</div>
				<div class="truncate text-xs text-muted-foreground">
					{baseName(last.model)} · ctx {last.ctxSize ?? 'default'} · GPU {last.gpu ? 'on' : 'off'} · port
					{last.port}
				</div>
			</div>
		</button>
		{#if loadingModel}
			<LoaderCircle class="size-4 shrink-0 animate-spin text-warning" />
		{/if}
		{#if running}
			<Button disabled={app.busy} onclick={() => app.stop()}>
				<Square class="size-3.5" /> Stop
			</Button>
		{:else}
			<Button variant="primary" disabled={app.busy} onclick={start}>
				<Play class="size-3.5" /> Start
			</Button>
		{/if}
	</div>
{/if}
