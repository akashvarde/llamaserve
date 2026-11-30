<!--
  Beginner setup guide (popup). Opens from the header "Guide" button, and by itself on first launch.
  Screens: welcome → 1 llama.cpp → 2 models → 3 launch → saved (preset card + live status) → Launch tab.
  It only points to official pages and asks for folders; it never downloads or installs anything.
-->
<script lang="ts">
	import {
		ArrowRight,
		CircleCheck,
		CircleAlert,
		ExternalLink,
		FolderOpen,
		Lightbulb,
		LoaderCircle,
		X
	} from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import Button from '#lib/components/common/Button.svelte';
	import ModelTable from '#lib/components/ModelTable.svelte';
	import FoundRuntimes from '#lib/components/FoundRuntimes.svelte';
	import ChatTemplateField from '#lib/components/ChatTemplateField.svelte';
	import { openExternal, pickFolder } from '#lib/api/backend.js';
	import type { Preset } from '#lib/api/types.js';
	import { app } from '#lib/stores/app.svelte.js';
	import { baseName, inputClass } from '#lib/helpers.js';
	import { RECOMMENDATIONS, hfUrl, matchingRow } from '#lib/recommendations.js';
	import { cn } from '#lib/utils.js';

	const LLAMA_CPP_INSTALL_URL = 'https://github.com/ggml-org/llama.cpp/blob/master/docs/install.md';
	/** Suggested on first run only; llama-server's own default (8080) clashes with many dev tools. */
	const SUGGESTED_PORT = 1122;

	type Screen = 'welcome' | 'llama' | 'models' | 'launch' | 'saved';
	const STEPS: { id: Screen; label: string }[] = [
		{ id: 'llama', label: 'Runtime' },
		{ id: 'models', label: 'Models' },
		{ id: 'launch', label: 'Launch' }
	];

	let screen = $state<Screen>('welcome');
	let llamaChoice = $state<'have' | 'install' | null>(app.runtimeOk ? 'have' : null);
	let modelChoice = $state<'have' | 'need' | null>(app.models.length ? 'have' : null);
	let port = $state(
		!app.settings.launchedOnce && app.settings.server.port === 8080
			? SUGGESTED_PORT
			: app.settings.server.port
	);
	let saved = $state<Preset | null>(null);
	/** Show the folder options even though a llama.cpp found on this PC is in use. */
	let pickInstead = $state(false);
	let startError = $state<string | null>(null);

	let stepIndex = $derived(STEPS.findIndex((s) => s.id === screen));
	let hw = $derived(app.hardware);
	let fitRow = $derived(matchingRow(hw));
	let portOk = $derived(Number.isInteger(port) && port > 0 && port < 65536);
	let hasGpu = $derived((hw?.gpus.length ?? 0) > 0);
	let usingPath = $derived(app.runtimeOk && app.activeRuntime?.source === 'path' && !pickInstead);

	async function pickLlamaFolder() {
		const folder = await pickFolder('Select the folder where you installed llama.cpp');
		if (folder) {
			await app.addRuntime(folder);
			if (app.runtimeInfo[folder]?.exe) app.setActiveRuntime(folder);
		}
	}

	async function pickModelFolder() {
		const dir = await pickFolder('Select the folder that contains your model (GGUF) files');
		if (dir) await app.addModelDir(dir);
	}

	async function saveAndLaunch() {
		const model = app.selectedModel;
		if (!model || !portOk) return;
		app.settings.server.port = port;
		app.save();
		saved = app.savePreset(`${model.name} · quick start`);
		startError = null;
		screen = 'saved';
		await app.start();
		if (app.server.phase === 'exited' || app.server.phase === 'stopped') {
			startError = 'The server did not start. The console in the Launch tab shows why.';
		}
	}

	function finish() {
		app.closeGuide();
		void goto(resolve('/server'));
	}

	let lastFolder = $derived(app.settings.runtimes.at(-1) ?? null);
	let lastInfo = $derived(lastFolder ? app.runtimeInfo[lastFolder] : null);

	const choiceClass = (on: boolean) =>
		cn(
			'flex flex-1 items-start gap-3 rounded-lg border-2 p-3.5 text-left transition-colors',
			on ? 'border-primary bg-highlight' : 'border-border bg-muted/40 hover:bg-accent'
		);
	const radioClass = (on: boolean) =>
		cn(
			'mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full border-2',
			on ? 'border-primary' : 'border-muted-foreground/50'
		);
	const partNum =
		'flex size-6 shrink-0 items-center justify-center rounded-full border-2 border-primary text-xs font-bold text-primary';
</script>

{#snippet choice(on: boolean, title: string, sub: string, pick: () => void)}
	<button type="button" class={choiceClass(on)} onclick={pick} aria-pressed={on}>
		<span class={radioClass(on)}>
			{#if on}<span class="size-2 rounded-full bg-primary"></span>{/if}
		</span>
		<span>
			<span class="block text-sm font-semibold">{title}</span>
			<span class="block text-xs text-muted-foreground">{sub}</span>
		</span>
	</button>
{/snippet}

{#snippet tip(text: string)}
	<p class="flex items-start gap-2 text-xs text-muted-foreground">
		<Lightbulb class="mt-px size-3.5 shrink-0 text-primary" />
		<span><b class="text-foreground">Tip:</b> {text}</span>
	</p>
{/snippet}

<div
	class="fixed inset-x-0 top-11 bottom-0 z-50 flex items-center justify-center bg-black/70 p-6"
	role="presentation"
>
	<div
		role="dialog"
		aria-modal="true"
		aria-label="Setup guide"
		class="flex max-h-full w-full max-w-2xl flex-col rounded-xl border bg-card text-card-foreground shadow-2xl"
	>
		<!-- Header -->
		<div class="flex items-center gap-3 px-6 pt-5">
			{#if screen !== 'welcome'}
				<img src="/llamaserve-icon.svg" alt="" class="size-8" />
				<div class="min-w-0 flex-1">
					<div class="font-semibold">Set up llamaserve</div>
					<div class="text-xs text-muted-foreground">
						Quick guide for new users. All other settings are on the main dashboard.
					</div>
				</div>
			{:else}
				<span class="flex-1"></span>
			{/if}
			<Button size="sm" variant="ghost" aria-label="Close guide" onclick={() => app.closeGuide()}>
				<X class="size-4" />
			</Button>
		</div>

		<!-- Step bar -->
		{#if stepIndex >= 0}
			<ol class="flex items-center gap-3 px-6 pt-4">
				{#each STEPS as s, i (s.id)}
					<li class="flex items-center gap-2 text-sm font-medium">
						<span
							class={cn(
								'flex size-6 items-center justify-center rounded-full text-xs font-bold',
								i < stepIndex && 'bg-success text-background',
								i === stepIndex && 'bg-primary text-primary-foreground',
								i > stepIndex && 'border text-muted-foreground'
							)}
						>
							{i + 1}
						</span>
						<span class={i > stepIndex ? 'text-muted-foreground' : ''}>{s.label}</span>
					</li>
					{#if i < STEPS.length - 1}
						<li
							aria-hidden="true"
							class={cn('h-0.5 flex-1 rounded', i < stepIndex ? 'bg-success' : 'bg-border')}
						></li>
					{/if}
				{/each}
			</ol>
		{/if}

		<!-- Body -->
		<div class="min-h-0 flex-1 space-y-5 overflow-y-auto px-6 py-5">
			{#if screen === 'welcome'}
				<div class="flex flex-col items-center gap-3 py-2 text-center">
					<img src="/llamaserve-icon.svg" alt="" class="size-24" />
					<h2 class="text-2xl font-bold">llamaserve</h2>
					<p class="max-w-md text-sm text-muted-foreground">
						A GUI launcher for <b class="text-foreground">llama.cpp</b>, without losing the raw
						control. Launch your LLMs on your own machine, faster and with ease.
					</p>
				</div>
				<ul class="mx-auto grid max-w-lg grid-cols-2 gap-x-6 gap-y-2 text-sm">
					{#each ['Save your presets', 'All your model files in one place', 'Swap models easily', 'Turn the GPU on or off', 'See your hardware stats', 'Full llama-server flags when you need them'] as item (item)}
						<li class="flex items-start gap-2">
							<CircleCheck class="mt-0.5 size-4 shrink-0 text-success" />
							{item}
						</li>
					{/each}
				</ul>
			{:else if screen === 'llama'}
				<div>
					<h2 class="text-lg font-semibold">Where is your llama.cpp?</h2>
					<p class="text-sm text-muted-foreground">
						llamaserve runs on llama.cpp. You need to install it, or select its folder.
					</p>
				</div>
				{#if usingPath && app.activeRuntime}
					<div class="space-y-2 rounded-lg border border-success/40 bg-success/10 p-4">
						<p class="flex items-center gap-2 text-sm font-semibold text-success">
							<CircleCheck class="size-4" />
							Using <span class="font-mono">{app.activeRuntime.folder}</span> detected on this PC{app
								.activeRuntime.version
								? ` · ${app.activeRuntime.version}`
								: ''}
						</p>
						<p class="text-xs text-muted-foreground">
							llama.cpp installation found. This is your local installation. You can add other
							llama.cpp installs (other versions, or CUDA / Vulkan builds) and switch between them
							in the Runtime settings any time.
						</p>
						<button
							type="button"
							class="text-xs text-muted-foreground underline underline-offset-2 hover:text-foreground"
							onclick={() => (pickInstead = true)}
						>
							Use a folder instead
						</button>
					</div>
				{:else}
					<FoundRuntimes />
					<div class="flex gap-3">
						{@render choice(
							llamaChoice === 'have',
							'I already have it',
							'Select the folder where llama.cpp is installed',
							() => (llamaChoice = 'have')
						)}
						{@render choice(
							llamaChoice === 'install',
							'I need to install it',
							'We’ll take you to the official site. Install it, then select its folder',
							() => (llamaChoice = 'install')
						)}
					</div>

					{#if llamaChoice}
						<div class="space-y-4 rounded-lg border p-4">
							{#if llamaChoice === 'install'}
								<div class="flex gap-3">
									<span class={partNum}>1</span>
									<div class="flex-1 space-y-2.5">
										<div class="text-sm font-semibold">
											Install llama.cpp from the official site
										</div>
										<Button onclick={() => openExternal(LLAMA_CPP_INSTALL_URL)}>
											Open llama.cpp install page <ExternalLink class="size-3.5" />
										</Button>
										{#if hasGpu}
											{@render tip(
												'You have a GPU. llama.cpp also offers extra files or installers for GPUs; choose the one that suits your machine.'
											)}
										{/if}
									</div>
								</div>
								<hr />
							{/if}
							<div class="flex gap-3">
								{#if llamaChoice === 'install'}<span class={partNum}>2</span>{/if}
								<div class="flex-1 space-y-2.5">
									<div class="text-sm font-semibold">
										Select the folder where you installed llama.cpp
									</div>
									<Button variant="primary" onclick={pickLlamaFolder}>
										<FolderOpen class="size-4" /> Select folder
									</Button>
									{#if app.runtimeOk && app.activeRuntime?.source === 'folder'}
										<p class="flex items-center gap-1.5 text-xs text-success">
											<CircleCheck class="size-3.5" />
											Found {baseName(app.activeRuntime.exe ?? '')}{app.activeRuntime.version
												? ` ${app.activeRuntime.version}`
												: ''} in
											<span class="truncate font-mono">{app.activeRuntime.folder}</span>
										</p>
									{:else if lastInfo && !lastInfo.exe}
										<p class="flex items-center gap-1.5 text-xs text-warning">
											<CircleAlert class="size-3.5" />
											No llama-server in that folder. Pick the folder that contains llama-server.
										</p>
									{/if}
								</div>
							</div>
						</div>
					{/if}
				{/if}
			{:else if screen === 'models'}
				<div>
					<h2 class="text-lg font-semibold">Select a model (GGUF) file</h2>
					<p class="text-sm text-muted-foreground">
						A GGUF is a model packed in one file. llamaserve finds every .gguf in a folder,
						subfolders included.
					</p>
				</div>
				<div class="flex gap-3">
					{@render choice(
						modelChoice === 'have',
						'I have GGUF files',
						'Select the folder they are in',
						() => (modelChoice = 'have')
					)}
					{@render choice(
						modelChoice === 'need',
						'I need a model',
						'We’ll suggest a few to start with',
						() => (modelChoice = 'need')
					)}
				</div>

				{#if modelChoice}
					<div class="space-y-4 rounded-lg border p-4">
						{#if modelChoice === 'need'}
							<div class="flex gap-3">
								<span class={partNum}>1</span>
								<div class="min-w-0 flex-1 space-y-2.5">
									<div class="text-sm font-semibold">Get a GGUF from its Hugging Face page</div>
									<div class="overflow-hidden rounded-md border">
										<table class="w-full text-sm">
											<thead class="bg-muted text-xs text-muted-foreground">
												<tr>
													<th class="px-3 py-2 text-left font-medium">Your machine</th>
													<th class="px-3 py-2 text-left font-medium">Model</th>
													<th class="px-3 py-2 text-right font-medium">Model page</th>
												</tr>
											</thead>
											<tbody>
												{#each RECOMMENDATIONS as r, i (r.hardware)}
													<tr class={cn('border-t', i === fitRow && 'bg-highlight')}>
														<td class="px-3 py-2">
															<div class="font-medium">{r.hardware}</div>
															{#if i === fitRow}
																<span class="text-xs font-semibold text-primary">Fits your PC</span>
															{/if}
														</td>
														<td class="px-3 py-2">
															<div>{r.model}</div>
															{#if r.note}
																<div class="text-xs text-muted-foreground">{r.note}</div>
															{/if}
														</td>
														<td class="px-3 py-2 text-right whitespace-nowrap">
															{#each r.links as l, j (l.repo)}
																{#if j > 0}<span class="text-muted-foreground"> · </span>{/if}
																<button
																	type="button"
																	class="inline-flex items-center gap-1 text-xs text-primary hover:underline"
																	onclick={() => openExternal(hfUrl(l.repo))}
																>
																	{l.label}
																	<ExternalLink class="size-3" />
																</button>
															{/each}
														</td>
													</tr>
												{/each}
											</tbody>
										</table>
									</div>
									{@render tip(
										'On the model page, pick a Q4 file (Q4_K_M or UD-Q4_K_XL). It is a good balance of size and quality.'
									)}
								</div>
							</div>
							<hr />
						{/if}
						<div class="flex gap-3">
							{#if modelChoice === 'need'}<span class={partNum}>2</span>{/if}
							<div class="min-w-0 flex-1 space-y-2.5">
								<div class="text-sm font-semibold">
									Select the folder that contains your model (GGUF) files
								</div>
								<Button variant="primary" onclick={pickModelFolder}>
									<FolderOpen class="size-4" /> Select folder
								</Button>
								{#if app.scanning}
									<p class="text-xs text-muted-foreground">Scanning…</p>
								{:else if app.models.length}
									<p class="text-xs text-muted-foreground">
										{app.models.length} found. Click one to use it:
									</p>
									<div class="max-h-60 overflow-y-auto">
										<ModelTable models={app.modelsSorted} />
									</div>
								{:else if app.settings.modelDirs.length}
									<p class="flex items-center gap-1.5 text-xs text-warning">
										<CircleAlert class="size-3.5" /> No .gguf files found there yet.
									</p>
								{/if}
							</div>
						</div>
					</div>
				{/if}
			{:else if screen === 'launch'}
				<div>
					<h2 class="text-lg font-semibold">Launch settings</h2>
					<p class="text-sm text-muted-foreground">
						Saved as your first preset. Context size, vision and chat template are in the Launch tab
						of the dashboard.
					</p>
				</div>
				<label class="block space-y-1.5">
					<span class="text-xs font-medium text-muted-foreground uppercase">Model</span>
					<select
						class={inputClass}
						value={app.settings.selectedModel ?? ''}
						onchange={(e) => app.selectModel(e.currentTarget.value || null)}
					>
						<option value="">Select a model…</option>
						{#each app.modelsSorted as m (m.path)}
							<option value={m.path}>
								{app.settings.favorites.includes(m.path) ? '★ ' : ''}{m.name}{m.quant
									? ` · ${m.quant}`
									: ''}
							</option>
						{/each}
					</select>
				</label>
				{#if app.selectedModel?.chatTemplate === false}
					<ChatTemplateField />
				{/if}
				<div class="grid grid-cols-2 gap-4">
					<label class="block space-y-1.5">
						<span class="text-xs font-medium text-muted-foreground uppercase">Port</span>
						<input class={inputClass} type="number" min="1" max="65535" bind:value={port} />
						<span class="block text-xs text-muted-foreground">
							{portOk ? 'Change it any time.' : 'Use a number from 1 to 65535.'}
						</span>
					</label>
					<div class="space-y-1.5">
						<span class="block text-xs font-medium text-muted-foreground uppercase">GPU</span>
						<button
							type="button"
							role="switch"
							aria-checked={app.settings.run.gpu}
							aria-label="GPU"
							class="flex h-9.5 w-full items-center gap-3 rounded-md border bg-background px-3 text-sm"
							onclick={() => {
								app.settings.run.gpu = !app.settings.run.gpu;
								app.save();
							}}
						>
							<span
								class={cn(
									'relative h-5 w-9 rounded-full transition-colors',
									app.settings.run.gpu ? 'bg-primary' : 'bg-accent'
								)}
							>
								<span
									class={cn(
										'absolute top-0.5 size-4 rounded-full bg-white transition-all',
										app.settings.run.gpu ? 'left-4.5' : 'left-0.5'
									)}
								></span>
							</span>
							{app.settings.run.gpu ? 'Enabled' : 'Disabled (CPU only)'}
						</button>
						{#if app.noNvidiaGpu}
							<span class="block text-xs text-muted-foreground">
								{app.settings.run.gpu
									? 'No NVIDIA GPU detected. With integrated graphics (most laptops), turning the GPU off is usually faster.'
									: 'No NVIDIA GPU detected, so the GPU is off. Have a separate AMD or Intel graphics card? Turn it on.'}
							</span>
						{/if}
					</div>
				</div>
				<label class="flex items-center gap-2 text-sm">
					<input
						type="checkbox"
						class="size-4 accent-primary"
						checked={!app.settings.noAutoOpenChat}
						onchange={(e) => {
							app.settings.noAutoOpenChat = !e.currentTarget.checked;
							app.save();
						}}
					/>
					Open the chat in my browser when it’s ready
				</label>
			{:else if screen === 'saved' && saved}
				<div class="flex flex-col items-center gap-2 text-center">
					<img src="/llamaserve-icon.svg" alt="" class="size-16" />
					<h2 class="text-lg font-semibold">
						{app.server.phase === 'ready' ? 'Preset saved · running' : 'Preset saved · launching'}
					</h2>
					{#if app.server.phase === 'ready'}
						<p class="text-sm">
							<b>Congratulations!</b> You’ve launched your first LLM with llamaserve.
						</p>
						<p class="text-sm text-muted-foreground">
							From next time, use the main dashboard: start this preset in one click, and explore
							more settings like context size, vision models and chat templates.
						</p>
					{:else}
						<p class="text-sm text-muted-foreground">
							Starting your model, this takes a few seconds.
						</p>
					{/if}
				</div>
				<div class="rounded-md border px-3 py-2">
					<div class="truncate text-sm font-medium">{saved.name}</div>
					<div class="truncate text-xs text-muted-foreground">
						{baseName(saved.model)} · ctx {saved.ctxSize ?? 'default'} · GPU {saved.gpu
							? 'on'
							: 'off'} · port {app.settings.server.port}
					</div>
				</div>
				<p class="flex items-center justify-center gap-2 text-sm">
					{#if startError}
						<CircleAlert class="size-4 text-destructive" />
						<span class="text-destructive">{startError}</span>
					{:else if app.server.phase === 'ready'}
						<CircleCheck class="size-4 text-success" /> Online on port {app.server.port}
					{:else}
						<LoaderCircle class="size-4 animate-spin text-warning" />
						{app.server.phase === 'loading' ? 'Loading the model…' : 'Starting llama-server…'}
					{/if}
				</p>
			{/if}
		</div>

		<!-- Footer -->
		<div class="flex items-center gap-2 border-t px-6 py-4">
			{#if screen === 'welcome'}
				<button
					type="button"
					class="text-xs text-muted-foreground hover:text-foreground"
					onclick={() => app.closeGuide()}
				>
					Skip, I know my way around
				</button>
				<span class="flex-1"></span>
				<Button variant="primary" onclick={() => (screen = 'llama')}>
					Get started <ArrowRight class="size-4" />
				</Button>
			{:else if screen === 'saved'}
				<span class="flex-1"></span>
				<Button onclick={() => app.closeGuide()}>Close</Button>
				<Button variant="primary" onclick={finish}>
					Go to Launch <ArrowRight class="size-4" />
				</Button>
			{:else}
				<button
					type="button"
					class="text-xs text-muted-foreground hover:text-foreground"
					onclick={() => app.closeGuide()}
				>
					Skip, I’ll set it up myself
				</button>
				<span class="flex-1"></span>
				<Button
					onclick={() =>
						(screen = screen === 'llama' ? 'welcome' : screen === 'models' ? 'llama' : 'models')}
				>
					Back
				</Button>
				{#if screen === 'llama'}
					<Button variant="primary" disabled={!app.runtimeOk} onclick={() => (screen = 'models')}>
						Next
					</Button>
				{:else if screen === 'models'}
					<Button variant="primary" disabled={!app.modelOk} onclick={() => (screen = 'launch')}>
						Next
					</Button>
				{:else}
					<Button
						variant="primary"
						disabled={!app.modelOk || !app.runtimeOk || !portOk || app.busy}
						onclick={saveAndLaunch}
					>
						Save settings & launch
					</Button>
				{/if}
			{/if}
		</div>
	</div>
</div>
