<script lang="ts">
	import './layout.css';
	import { onMount } from 'svelte';
	import type { LayoutProps } from './$types';
	import HardwareBar from '#lib/components/HardwareBar.svelte';
	import Stepper from '#lib/components/Stepper.svelte';
	import LastLaunchBar from '#lib/components/LastLaunchBar.svelte';
	import SetupGuide from '#lib/components/SetupGuide.svelte';
	import HelpPanel from '#lib/components/HelpPanel.svelte';
	import ThemePicker from '#lib/components/ThemePicker.svelte';
	import WindowControls from '#lib/components/WindowControls.svelte';
	import { BookOpen, FolderOpen, Heart } from '@lucide/svelte';
	import { openDataDir } from '#lib/api/backend.js';
	import { app } from '#lib/stores/app.svelte.js';

	let { children }: LayoutProps = $props();

	onMount(() => {
		void app.init();
	});
</script>

<div class="flex min-h-screen flex-col">
	<!--
	  Doubles as the window title bar: drag it to move the window, double-click to maximize.
	  Windows: native bar is off, our own buttons on the right. macOS: native buttons sit on the left
	  (overlay title bar), so the header leaves room. Linux: native title bar stays, header is just a header.
	-->
	<header
		data-tauri-drag-region
		class={[
			'sticky top-0 z-40 flex h-11 shrink-0 items-center gap-2 border-b bg-background select-none',
			app.platform === 'macos' ? 'pl-20' : 'pl-6',
			app.platform === 'windows' ? 'pr-0' : 'pr-6'
		]}
	>
		<img data-tauri-drag-region src="/llamaserve-icon.svg" alt="" class="size-6" />
		<span data-tauri-drag-region class="font-semibold">llamaserve</span>
		<span data-tauri-drag-region class="text-xs text-muted-foreground">v0.2.0</span>
		<div data-tauri-drag-region class="h-full flex-1"></div>
		<button
			type="button"
			class="flex items-center gap-1.5 rounded-md px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
			onclick={() => (app.helpOpen = true)}
		>
			<Heart class="size-3.5" /> Help us improve
		</button>
		<button
			type="button"
			class="flex items-center gap-1.5 rounded-md px-2 py-1 text-xs text-muted-foreground hover:bg-accent hover:text-foreground"
			onclick={() => app.openGuide()}
		>
			<BookOpen class="size-3.5" /> Guide
		</button>
		<ThemePicker />
		<span data-tauri-drag-region class="ml-4 flex items-center gap-2 text-xs text-muted-foreground">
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
		{#if app.platform === 'windows'}
			<span class="ml-3"></span>
			<WindowControls />
		{/if}
	</header>

	<main class="mx-auto w-full max-w-6xl flex-1 space-y-5 p-6">
		<section class="space-y-3">
			<h2 class="text-xs font-bold tracking-wider text-foreground/80 uppercase">System info</h2>
			<HardwareBar />
		</section>

		<hr />

		{#if app.ready && app.settings.lastLaunch}
			<section class="space-y-3">
				<h2 class="text-xs font-bold tracking-wider text-foreground/80 uppercase">Last launched</h2>
				<LastLaunchBar />
			</section>

			<hr />
		{/if}

		<section class="space-y-3">
			<h2 class="text-xs font-bold tracking-wider text-foreground/80 uppercase">
				Launch llama-server in 3 steps
			</h2>
			<Stepper />
		</section>
		{#if app.ready}
			{@render children()}
		{:else}
			<p class="text-sm text-muted-foreground">Loading settings…</p>
		{/if}
	</main>

	{#if app.ready && app.guideOpen}
		<SetupGuide />
	{/if}
	{#if app.helpOpen}
		<HelpPanel />
	{/if}

	<footer class="flex justify-between gap-4 border-t px-6 py-2 text-xs text-muted-foreground">
		<button
			type="button"
			class="flex min-w-0 items-center gap-1.5 hover:text-foreground"
			title="Your settings, presets and logs live here. Click to open the folder."
			onclick={() => openDataDir()}
		>
			<FolderOpen class="size-3.5 shrink-0" />
			<span class="shrink-0">Your data:</span>
			<span class="truncate underline underline-offset-2">{app.dataDir || '…'}</span>
		</button>
		{#if app.saveError}<span class="text-destructive">Save failed: {app.saveError}</span>{/if}
	</footer>
</div>
