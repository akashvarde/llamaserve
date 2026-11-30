<!--
  Chat template: one optional .jinja file. Empty = the template inside the model (no flag).
  Used by the Launch tab and the guide (guide shows it only when the model has none).
-->
<script lang="ts">
	import { FolderOpen, X } from '@lucide/svelte';
	import { pickFile } from '#lib/api/backend.js';
	import Button from '#lib/components/common/Button.svelte';
	import { app } from '#lib/stores/app.svelte.js';
	import { inputClass } from '#lib/helpers.js';

	let file = $derived(app.settings.run.templateFile.trim());
	let missing = $derived(app.selectedModel?.chatTemplate === false);

	function set(path: string) {
		app.settings.run.templateFile = path;
		app.save();
	}

	async function browse() {
		const f = await pickFile('Select a chat template', [
			{ name: 'Jinja template', extensions: ['jinja', 'j2', 'txt'] }
		]);
		if (f) set(f);
	}
</script>

<div class="space-y-1.5">
	<span class="block text-xs font-medium text-muted-foreground uppercase">Chat template</span>
	<div class="flex gap-2">
		<div class="relative flex-1">
			<input
				class="{inputClass} pr-8 font-mono text-xs"
				placeholder="Path to a .jinja file (optional)"
				bind:value={app.settings.run.templateFile}
				oninput={() => app.save()}
			/>
			{#if file}
				<button
					type="button"
					class="absolute top-1/2 right-2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
					aria-label="Clear chat template"
					onclick={() => set('')}
				>
					<X class="size-3.5" />
				</button>
			{/if}
		</div>
		<Button onclick={browse}><FolderOpen class="size-3.5" /> Browse</Button>
	</div>
	{#if file}
		<span class="block text-xs text-muted-foreground">Sent as --chat-template-file.</span>
	{:else if missing}
		<span class="block text-xs text-warning">
			This model has no chat template, so replies may be broken. Get
			<code class="font-mono">chat_template.jinja</code> from the original model’s Hugging Face page and
			pick it here.
		</span>
	{:else}
		<span class="block text-xs text-muted-foreground">
			Empty uses the template inside the model (recommended).
		</span>
	{/if}
</div>
