<!--
  Step 3 (Server): server settings row, model + launch settings, presets, Start/Stop, live console.
  "Check" is a dry run; "Start" runs the same checks, then launches.
-->
<script lang="ts">
	import {
		Play,
		Save,
		Trash2,
		Copy,
		Check,
		Terminal,
		Square,
		ListChecks,
		Eraser,
		FolderOpen,
		X,
		ExternalLink
	} from '@lucide/svelte';
	import { pickFile } from '#lib/api/backend.js';
	import Button from '#lib/components/common/Button.svelte';
	import Panel from '#lib/components/common/Panel.svelte';
	import ServerSettingsRow from '#lib/components/ServerSettingsRow.svelte';
	import { app, type ConsoleLine } from '#lib/stores/app.svelte.js';
	import type { Preset, ServerPhase, TemplateMode } from '#lib/api/types.js';
	import { cn } from '#lib/utils.js';
	import { baseName, inputClass } from '#lib/helpers.js';

	const save = () => app.save();

	let presetName = $state('');
	let copied = $state(false);
	let consoleEl = $state<HTMLDivElement>();

	let favs = $derived(new Set(app.settings.favorites));
	let mmprojSuggestions = $derived(app.selectedModel?.mmprojCandidates ?? []);

	const templateModes: { id: TemplateMode; label: string }[] = [
		{ id: 'model', label: 'From model' },
		{ id: 'text', label: 'Text' },
		{ id: 'file', label: 'File' }
	];

	function setMmproj(path: string) {
		app.settings.run.mmproj = path;
		save();
	}

	async function browseMmproj() {
		const f = await pickFile('Select an mmproj .gguf file', [
			{ name: 'GGUF', extensions: ['gguf'] }
		]);
		if (f) setMmproj(f);
	}

	async function browseTemplate() {
		const f = await pickFile('Select a chat template', [
			{ name: 'Jinja template', extensions: ['jinja', 'j2', 'txt'] }
		]);
		if (f) {
			app.settings.run.templateFile = f;
			save();
		}
	}
	let modelMissing = $derived(!!app.settings.selectedModel && !app.selectedModel);

	const toneClass: Record<ConsoleLine['tone'], string> = {
		info: 'text-console-foreground/60',
		ok: 'text-success',
		warn: 'text-warning',
		error: 'text-destructive',
		out: 'text-console-foreground/90',
		err: 'text-console-foreground/60',
		app: 'text-primary'
	};

	const phaseBadge: Record<ServerPhase, { text: string; cls: string }> = {
		stopped: { text: 'Stopped', cls: 'bg-accent text-muted-foreground' },
		starting: { text: 'Starting…', cls: 'bg-warning/15 text-warning animate-pulse' },
		loading: { text: 'Loading model…', cls: 'bg-warning/15 text-warning animate-pulse' },
		ready: { text: 'Ready', cls: 'bg-success/15 text-success' },
		exited: { text: 'Exited', cls: 'bg-destructive/15 text-destructive' }
	};

	// Keep the console pinned to the bottom while new lines arrive (unless the user scrolled up).
	$effect(() => {
		void app.consoleLines.length;
		const el = consoleEl;
		if (!el) return;
		const nearBottom = el.scrollHeight - el.scrollTop - el.clientHeight < 80;
		if (nearBottom) queueMicrotask(() => (el.scrollTop = el.scrollHeight));
	});

	function addPreset() {
		app.savePreset(presetName || app.selectedModel?.name || 'Preset');
		presetName = '';
	}

	function presetModelName(p: Preset) {
		return app.models.find((m) => m.path === p.model)?.name ?? baseName(p.model);
	}

	async function copyCommand() {
		if (!app.server.command) return;
		try {
			await navigator.clipboard.writeText(app.server.command);
			copied = true;
			setTimeout(() => (copied = false), 1500);
		} catch (err) {
			console.error('clipboard failed:', err);
		}
	}
</script>

<div class="grid grid-cols-5 gap-5">
	<div class="col-span-5"><ServerSettingsRow /></div>
	<Panel title="Launch settings" class="col-span-3">
		<div class="space-y-4">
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
							{favs.has(m.path) ? '★ ' : ''}{m.name}{m.quant ? ` · ${m.quant}` : ''}
						</option>
					{/each}
				</select>
				{#if modelMissing}
					<span class="block text-xs text-destructive">
						Saved model not found anymore: {baseName(app.settings.selectedModel ?? '')}
					</span>
				{/if}
			</label>

			<div class="grid grid-cols-2 gap-4">
				<label class="block space-y-1.5">
					<span class="text-xs font-medium text-muted-foreground uppercase">Context size</span>
					<input
						class={inputClass}
						type="number"
						min="1"
						step="1024"
						placeholder="model default"
						bind:value={app.settings.run.ctxSize}
						oninput={save}
					/>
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
							save();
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
				</div>
			</div>

			<!-- Vision projector: per model, so it lives here (saved in presets), not in the Server row -->
			<div class="space-y-1.5">
				<span class="block text-xs font-medium text-muted-foreground uppercase">
					Vision (mmproj)
				</span>
				<div class="flex gap-2">
					<input
						class="{inputClass} font-mono text-xs"
						placeholder="Off. Or path to an mmproj-*.gguf file"
						bind:value={app.settings.run.mmproj}
						oninput={save}
					/>
					<Button onclick={browseMmproj}><FolderOpen class="size-3.5" /> Browse</Button>
					{#if app.settings.run.mmproj}
						<Button variant="ghost" aria-label="Clear mmproj" onclick={() => setMmproj('')}>
							<X class="size-3.5" />
						</Button>
					{/if}
				</div>
				{#if mmprojSuggestions.length && !app.settings.run.mmproj}
					<div class="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
						Found next to this model:
						{#each mmprojSuggestions as path (path)}
							<button
								type="button"
								class="rounded border bg-secondary px-2 py-0.5 font-mono hover:bg-accent"
								title={path}
								onclick={() => setMmproj(path)}
							>
								Use {baseName(path)}
							</button>
						{/each}
					</div>
				{/if}
				<span class="block text-xs text-muted-foreground">
					Lets the server accept images (vision models). Leave empty for text-only.
				</span>
			</div>

			<!-- Chat template override -->
			<div class="space-y-1.5">
				<span class="block text-xs font-medium text-muted-foreground uppercase">Chat template</span>
				<div class="inline-flex rounded-md border bg-background p-0.5" role="radiogroup">
					{#each templateModes as m (m.id)}
						<button
							type="button"
							role="radio"
							aria-checked={app.settings.run.templateMode === m.id}
							class={cn(
								'rounded px-3 py-1 text-xs font-medium transition-colors',
								app.settings.run.templateMode === m.id
									? 'bg-secondary text-foreground shadow-sm'
									: 'text-muted-foreground hover:text-foreground'
							)}
							onclick={() => {
								app.settings.run.templateMode = m.id;
								save();
							}}
						>
							{m.label}
						</button>
					{/each}
				</div>
				{#if app.settings.run.templateMode === 'text'}
					<textarea
						class="{inputClass} min-h-20 font-mono text-xs"
						placeholder="A built-in name like chatml, llama3, gemma… or a full Jinja template"
						bind:value={app.settings.run.templateText}
						oninput={save}></textarea>
					<span class="block text-xs text-muted-foreground">Sent as --chat-template.</span>
				{:else if app.settings.run.templateMode === 'file'}
					<div class="flex gap-2">
						<input
							class="{inputClass} font-mono text-xs"
							placeholder="Path to a .jinja file"
							bind:value={app.settings.run.templateFile}
							oninput={save}
						/>
						<Button onclick={browseTemplate}><FolderOpen class="size-3.5" /> Browse</Button>
					</div>
					<span class="block text-xs text-muted-foreground">Sent as --chat-template-file.</span>
				{:else if app.selectedModel?.chatTemplate === false}
					<span class="block text-xs text-warning">
						This GGUF has no chat template embedded, so chat may not work. Choose Text or File.
					</span>
				{:else}
					<span class="block text-xs text-muted-foreground">
						Uses the template stored in the GGUF (recommended).
					</span>
				{/if}
			</div>

			<label class="block space-y-1.5">
				<span class="text-xs font-medium text-muted-foreground uppercase">Extra args</span>
				<textarea
					class="{inputClass} min-h-20 font-mono"
					placeholder="e.g. --jinja --temp 1.0 --top-k 64"
					bind:value={app.settings.run.extraArgs}
					oninput={save}></textarea>
			</label>

			<div class="flex items-center gap-2 border-t pt-4">
				<input class={inputClass} placeholder="Preset name (optional)" bind:value={presetName} />
				<Button disabled={!app.settings.selectedModel} onclick={addPreset}>
					<Save class="size-3.5" /> Save preset
				</Button>
				<Button
					disabled={app.busy}
					onclick={() => app.check()}
					title="Dry run: show what would happen"
				>
					<ListChecks class="size-3.5" /> Check
				</Button>
				{#if app.serverRunning}
					<Button
						class="w-28 border-destructive/60 text-destructive hover:bg-destructive/15"
						disabled={app.busy}
						onclick={() => app.stop()}
					>
						<Square class="size-3.5" /> Stop
					</Button>
				{:else}
					<Button variant="primary" class="w-28" disabled={app.busy} onclick={() => app.start()}>
						<Play class="size-3.5" /> Start
					</Button>
				{/if}
			</div>
		</div>
	</Panel>

	<Panel title="Presets" description="Click to load, then Start." class="col-span-2">
		{#if app.presets.length === 0}
			<p
				class="rounded-md border border-dashed px-4 py-6 text-center text-sm text-muted-foreground"
			>
				No presets yet. Set things up on the left and click <b>Save preset</b>.
			</p>
		{:else}
			<ul class="space-y-2">
				{#each app.presets as p (p.id)}
					<li class="flex items-center gap-2 rounded-md border px-3 py-2 hover:bg-accent">
						<button
							type="button"
							class="min-w-0 flex-1 text-left"
							onclick={() => app.applyPreset(p)}
						>
							<div class="truncate text-sm font-medium">{p.name}</div>
							<div class="truncate text-xs text-muted-foreground">
								{presetModelName(p)} · ctx {p.ctxSize ?? 'default'} · GPU {p.gpu
									? 'on'
									: 'off'}{p.mmproj ? ' · vision' : ''}{p.templateMode && p.templateMode !== 'model'
									? ' · custom template'
									: ''}
							</div>
						</button>
						<Button
							size="sm"
							variant="danger"
							aria-label="Delete preset"
							onclick={() => app.deletePreset(p.id)}
						>
							<Trash2 class="size-3.5" />
						</Button>
					</li>
				{/each}
			</ul>
		{/if}
	</Panel>

	<Panel class="col-span-5">
		<div class="mb-3 flex items-center justify-between gap-3">
			<div class="flex min-w-0 items-center gap-2 text-sm font-semibold">
				<Terminal class="size-4 shrink-0 text-muted-foreground" /> Console
				<span
					class={cn('rounded px-2 py-0.5 text-xs font-medium', phaseBadge[app.server.phase].cls)}
				>
					{phaseBadge[app.server.phase].text}{app.server.phase === 'exited' &&
					app.server.exitCode !== null
						? ` (code ${app.server.exitCode})`
						: ''}
				</span>
				{#if app.server.pid}
					<span class="text-xs font-normal text-muted-foreground">pid {app.server.pid}</span>
				{/if}
				{#if app.server.phase === 'ready' && app.serverUrl}
					<button
						type="button"
						class="flex items-center gap-1 truncate font-mono text-xs font-normal text-success underline underline-offset-2 hover:opacity-80"
						title="Open the built-in chat in your browser"
						onclick={() => app.openChat()}
					>
						{app.serverUrl}
						<ExternalLink class="size-3" />
					</button>
					<span class="text-xs font-normal text-muted-foreground">API: /v1</span>
				{/if}
			</div>
			<div class="flex items-center gap-1">
				{#if app.server.command}
					<Button size="sm" variant="ghost" onclick={copyCommand}>
						{#if copied}<Check class="size-3.5" /> Copied{:else}<Copy class="size-3.5" /> Copy command{/if}
					</Button>
				{/if}
				<Button size="sm" variant="ghost" onclick={() => app.clearConsole()}>
					<Eraser class="size-3.5" /> Clear
				</Button>
			</div>
		</div>
		<div
			bind:this={consoleEl}
			class="h-80 overflow-auto rounded-md border bg-console p-3 font-mono text-xs leading-relaxed text-console-foreground"
		>
			{#each app.consoleLines as line, i (i)}
				<div class={cn('break-all whitespace-pre-wrap', toneClass[line.tone])}>{line.text}</div>
			{:else}
				<div class="text-console-foreground/60">
					Press <b>Start</b> to launch llama-server, or <b>Check</b> for a dry run. Logs also go to data/logs/llama-server.log.
				</div>
			{/each}
		</div>
	</Panel>
</div>
