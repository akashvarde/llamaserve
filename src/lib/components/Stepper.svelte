<!--
  1 Runtime › 2 Models › 3 Launch
  Steps 1–2 show a tick when done. Step 3 shows the live server status plus controls:
    not ready          → amber "Finish steps 1–2", no buttons (nothing to click that does nothing)
    never launched     → ⚙ + "Set up ›" (opens the Launch page, so the first launch happens there)
    launched before    → ⚙ + ▶ Start (last settings, then jumps to the Launch page for logs)
    starting / loading → ⚙ + ■ Stop
    online             → ⚙ + ■ Stop
  Card body = link to the step's page (hover shows ›). Buttons sit outside the link.
-->
<script lang="ts">
	import {
		CircleCheck,
		CircleAlert,
		ChevronRight,
		ExternalLink,
		Settings,
		Play,
		Square
	} from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/common/Button.svelte';
	import { app } from '#lib/stores/app.svelte.js';
	import { baseName } from '#lib/helpers.js';
	import { cn } from '#lib/utils.js';

	const serverHref = resolve('/server');
	let serverActive = $derived(page.url.pathname === serverHref);

	let steps = $derived([
		{
			href: resolve('/runtime'),
			label: 'Runtime',
			ok: app.runtimeOk,
			hint: app.activeRuntime?.exe
				? `llama.cpp · ${baseName(app.activeRuntime.exe)}${app.activeRuntime.version ? ` ${app.activeRuntime.version}` : ''}`
				: 'llama.cpp · select your folder / installation'
		},
		{
			href: resolve('/models'),
			label: 'Models',
			ok: app.modelOk,
			hint:
				app.selectedModel?.name ??
				(app.models.length ? `${app.models.length} found, select one` : 'Add a model folder')
		}
	]);

	type Tone = 'muted' | 'warn' | 'ok' | 'error';
	let server = $derived.by((): { tone: Tone; text: string } => {
		const s = app.server;
		if (s.phase === 'ready') return { tone: 'ok', text: `Online :${s.port}` };
		if (s.phase === 'starting') return { tone: 'warn', text: 'Starting…' };
		if (s.phase === 'loading') return { tone: 'warn', text: 'Loading model…' };
		if (!app.runtimeOk || !app.modelOk) return { tone: 'warn', text: 'Finish steps 1–2' };
		if (!app.serverOk) return { tone: 'warn', text: 'Check host / port' };
		if (s.phase === 'exited') return { tone: 'error', text: `Exited (code ${s.exitCode ?? '?'})` };
		return { tone: 'muted', text: 'Offline' };
	});

	const dotClass: Record<Tone, string> = {
		muted: 'bg-muted-foreground/60',
		warn: 'bg-warning',
		ok: 'bg-success',
		error: 'bg-destructive'
	};
	const textClass: Record<Tone, string> = {
		muted: 'text-muted-foreground',
		warn: 'text-warning',
		ok: 'text-success',
		error: 'text-destructive'
	};

	const cardClass = (active: boolean) =>
		cn(
			'group flex min-w-0 flex-1 items-center gap-2 rounded-lg border bg-card pr-3 transition-colors hover:bg-accent',
			active && 'border-highlight-border bg-highlight hover:bg-highlight'
		);
	const numClass = (active: boolean) =>
		cn(
			'flex size-7 shrink-0 items-center justify-center rounded-full border text-xs font-semibold',
			active ? 'border-primary text-primary' : 'text-muted-foreground'
		);

	async function startFromBar() {
		await goto(serverHref);
		await app.start();
	}
</script>

<nav aria-label="Setup steps" class="flex items-center gap-2">
	{#each steps as step, i (step.href)}
		{@const active = page.url.pathname === step.href}
		{#if i > 0}<ChevronRight
				class="size-4 shrink-0 text-muted-foreground"
				aria-hidden="true"
			/>{/if}
		<div class={cardClass(active)}>
			<a href={step.href} class="flex min-w-0 flex-1 items-center gap-3 py-3 pl-4">
				<span class={numClass(active)}>{i + 1}</span>
				<span class="min-w-0 flex-1">
					<span class="block text-sm font-semibold">{step.label}</span>
					<span class="block truncate text-xs text-muted-foreground" title={step.hint}>
						{step.hint}
					</span>
				</span>
				<ChevronRight
					class="size-4 shrink-0 text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100"
				/>
			</a>
			{#if step.ok}
				<CircleCheck class="size-5 shrink-0 text-success" />
			{:else}
				<CircleAlert class="size-5 shrink-0 text-warning" />
			{/if}
		</div>
	{/each}

	<ChevronRight class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />

	<div class={cardClass(serverActive)}>
		<div class="flex min-w-0 flex-1 items-center gap-3 py-3 pl-4">
			<a href={serverHref} class={numClass(serverActive)} aria-label="Open Launch tab">3</a>
			<div class="min-w-0 flex-1">
				<a href={serverHref} class="block text-sm font-semibold">Launch</a>
				{#if app.server.phase === 'ready' && app.serverUrl}
					<button
						type="button"
						class="flex items-center gap-1 truncate text-xs text-success underline underline-offset-2 hover:opacity-80"
						title="Open {app.serverUrl} in your browser"
						onclick={() => app.openChat()}
					>
						<span class="size-2 shrink-0 rounded-full bg-success"></span>
						{server.text}
						<ExternalLink class="size-3 shrink-0" />
					</button>
				{:else}
					<a
						href={serverHref}
						class={cn('flex items-center gap-1.5 truncate text-xs', textClass[server.tone])}
					>
						<span
							class={cn(
								'size-2 shrink-0 rounded-full',
								dotClass[server.tone],
								server.tone === 'warn' && app.serverRunning && 'animate-pulse'
							)}
						></span>
						{server.text}
					</a>
				{/if}
			</div>
			<a href={serverHref} aria-label="Open Launch tab" class="shrink-0">
				<ChevronRight
					class="size-4 text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100"
				/>
			</a>
		</div>

		{#if app.serverRunning}
			<Button
				size="sm"
				class="px-2"
				aria-label="Launch settings"
				title="Launch settings"
				onclick={() => goto(serverHref)}
			>
				<Settings class="size-4" />
			</Button>
			<Button
				size="sm"
				class="border-destructive/60 text-destructive hover:bg-destructive/15"
				disabled={app.busy}
				onclick={() => app.stop()}
			>
				<Square class="size-3.5" /> Stop
			</Button>
		{:else if app.runOk && !app.settings.launchedOnce}
			<Button size="sm" onclick={() => goto(serverHref)}>Set up ›</Button>
		{:else if app.runOk}
			<Button
				size="sm"
				class="px-2"
				aria-label="Launch settings"
				title="Launch settings"
				onclick={() => goto(serverHref)}
			>
				<Settings class="size-4" />
			</Button>
			<Button size="sm" variant="primary" disabled={app.busy} onclick={startFromBar}>
				<Play class="size-3.5" /> Start
			</Button>
		{/if}
	</div>
</nav>
