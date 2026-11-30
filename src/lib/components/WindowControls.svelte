<!--
  Minimize / maximize / close for the custom title bar. Windows only: there the native bar is off
  (tauri.windows.conf.json, decorations: false). macOS keeps its native buttons (tauri.macos.conf.json),
  Linux keeps the native title bar, so this renders nothing there.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';

	let maximized = $state(false);

	const win = () => getCurrentWindow();

	async function refresh() {
		try {
			maximized = await win().isMaximized();
		} catch {
			/* not inside Tauri */
		}
	}

	onMount(() => {
		void refresh();
		let unlisten: (() => void) | undefined;
		win()
			.onResized(() => void refresh())
			.then((fn) => (unlisten = fn))
			.catch(() => {});
		return () => unlisten?.();
	});

	const btn =
		'flex h-full w-11 items-center justify-center text-muted-foreground transition-colors hover:bg-accent hover:text-foreground';
</script>

<div class="flex h-full self-stretch">
	<button
		type="button"
		class={btn}
		aria-label="Minimize"
		title="Minimize"
		onclick={() => void win().minimize()}
	>
		<svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
			<path d="M0 5h10" stroke="currentColor" stroke-width="1" />
		</svg>
	</button>
	<button
		type="button"
		class={btn}
		aria-label={maximized ? 'Restore' : 'Maximize'}
		title={maximized ? 'Restore' : 'Maximize'}
		onclick={() => void win().toggleMaximize()}
	>
		{#if maximized}
			<svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true" fill="none">
				<path d="M2.5 2.5V.5h7v7h-2" stroke="currentColor" stroke-width="1" />
				<rect x=".5" y="2.5" width="7" height="7" stroke="currentColor" stroke-width="1" />
			</svg>
		{:else}
			<svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true" fill="none">
				<rect x=".5" y=".5" width="9" height="9" stroke="currentColor" stroke-width="1" />
			</svg>
		{/if}
	</button>
	<button
		type="button"
		class="flex h-full w-11 items-center justify-center text-muted-foreground transition-colors hover:bg-[#c42b1c] hover:text-white"
		aria-label="Close"
		title="Close"
		onclick={() => void win().close()}
	>
		<svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
			<path d="M0 0l10 10M10 0L0 10" stroke="currentColor" stroke-width="1" />
		</svg>
	</button>
</div>
