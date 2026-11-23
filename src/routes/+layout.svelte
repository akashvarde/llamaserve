<script lang="ts">
	import './layout.css';
	import { onMount } from 'svelte';
	import type { LayoutProps } from './$types';
	import HardwareBar from '#lib/components/HardwareBar.svelte';
	import Stepper from '#lib/components/Stepper.svelte';
	import Guide from '#lib/components/Guide.svelte';
	import ThemePicker from '#lib/components/ThemePicker.svelte';
	import { Lightbulb } from '@lucide/svelte';
	import { app } from '#lib/stores/app.svelte.js';

	let { children }: LayoutProps = $props();

	onMount(() => {
		void app.init();
	});
</script>

<div class="flex min-h-screen flex-col">
	<header class="flex items-center gap-2 border-b px-6 py-3">
		<span class="size-2.5 rounded-full bg-primary"></span>
		<span class="font-semibold">llamaserve</span>
		<span class="text-xs text-muted-foreground">v0.1.0</span>
		<span class="ml-auto"><ThemePicker /></span>
		<span class="ml-4 flex items-center gap-2 text-xs text-muted-foreground">
			<span
				class={[
					'size-2 rounded-full',
					app.server.phase === 'ready' && 'bg-success',
					(app.server.phase === 'starting' || app.server.phase === 'loading') &&
						'animate-pulse bg-warning',
					app.server.phase === 'exited' && 'bg-destructive',
					app.server.phase === 'stopped' && 'bg-muted-foreground/50'
				]}
			></span>
			llama-server: {app.server.phase}
		</span>
	</header>

	<main class="mx-auto w-full max-w-6xl flex-1 space-y-5 p-6">
		<section class="space-y-3">
			<h2 class="text-xs font-bold tracking-wider text-foreground/80 uppercase">System info</h2>
			<HardwareBar />
		</section>

		<hr />

		<section class="space-y-3">
			<div class="flex items-center justify-between">
				<h2 class="text-xs font-bold tracking-wider text-foreground/80 uppercase">
					Launch llama-server in 3 steps
				</h2>
				{#if app.ready && app.settings.guideDismissed}
					<button
						type="button"
						class="flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground"
						onclick={() => app.showGuide()}
					>
						<Lightbulb class="size-3.5" /> How it works
					</button>
				{/if}
			</div>
			{#if app.ready && !app.settings.guideDismissed}
				<Guide />
			{/if}
			<Stepper />
		</section>
		{#if app.ready}
			{@render children()}
		{:else}
			<p class="text-sm text-muted-foreground">Loading settings…</p>
		{/if}
	</main>

	<footer class="flex justify-between gap-4 border-t px-6 py-2 text-xs text-muted-foreground">
		<span class="truncate" title={app.dataDir}>Data: {app.dataDir || '…'}</span>
		{#if app.saveError}<span class="text-destructive">Save failed: {app.saveError}</span>{/if}
	</footer>
</div>
