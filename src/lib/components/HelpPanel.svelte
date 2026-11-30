<!-- "Help us improve" popup: how to help, report an issue (GitHub or email), star the repo, what's new. -->
<script lang="ts">
	import { Bug, Check, Copy, ExternalLink, Heart, Sparkles, Star, X } from '@lucide/svelte';
	import Button from '#lib/components/common/Button.svelte';
	import { openExternal } from '#lib/api/backend.js';
	import { app } from '#lib/stores/app.svelte.js';
	import { WHATS_NEW } from '#lib/whatsNew.js';
	import { KNOWN_ISSUES } from '#lib/knownIssues.js';

	const REPO = 'https://github.com/akashvarde/llamaserve';
	const EMAIL = 'akashvarde2@gmail.com';

	let copied = $state(false);

	async function copyEmail() {
		try {
			await navigator.clipboard.writeText(EMAIL);
			copied = true;
			setTimeout(() => (copied = false), 1500);
		} catch (err) {
			console.error('clipboard failed:', err);
		}
	}
</script>

<div
	class="fixed inset-x-0 top-11 bottom-0 z-50 flex items-center justify-center bg-black/70 p-6"
	role="presentation"
>
	<div
		role="dialog"
		aria-modal="true"
		aria-label="Help us improve"
		class="flex max-h-full w-full max-w-xl flex-col rounded-xl border bg-card text-card-foreground shadow-2xl"
	>
		<div class="flex items-center gap-2 px-6 pt-5">
			<Heart class="size-4 text-primary" />
			<span class="flex-1 font-semibold">Help us improve</span>
			<Button size="sm" variant="ghost" aria-label="Close" onclick={() => (app.helpOpen = false)}>
				<X class="size-4" />
			</Button>
		</div>

		<div class="min-h-0 flex-1 space-y-5 overflow-y-auto px-6 py-5">
			<section class="space-y-2">
				<h2 class="text-base font-semibold">We need your help</h2>
				<p class="text-sm text-muted-foreground">
					llamaserve is young. The best help is using it on your machine and telling us what broke
					or what felt confusing, especially on macOS and Linux.
				</p>
			</section>

			<section class="space-y-2 rounded-lg border p-4">
				<h3 class="text-sm font-semibold">Report an issue</h3>
				<div class="flex flex-wrap items-center gap-2">
					<Button size="sm" onclick={() => openExternal(`${REPO}/issues/new`)}>
						<Bug class="size-3.5" /> Report on GitHub <ExternalLink class="size-3" />
					</Button>
					<Button size="sm" onclick={copyEmail}>
						{#if copied}<Check class="size-3.5 text-success" /> Copied{:else}<Copy
								class="size-3.5"
							/> Email{/if}
					</Button>
					<span class="text-xs text-muted-foreground select-all">{EMAIL}</span>
				</div>
			</section>

			<Button variant="primary" onclick={() => openExternal(REPO)}>
				<Star class="size-4" /> Star llamaserve on GitHub
			</Button>

			<section class="space-y-2">
				<h3 class="text-sm font-semibold">Known issues</h3>
				<p class="text-xs text-muted-foreground">
					Things we already know about and are working on. No need to report these.
				</p>
				<ul class="space-y-2">
					{#each KNOWN_ISSUES as issue (issue.title)}
						<li class="rounded-md border px-3 py-2">
							<div class="text-sm font-medium">{issue.title}</div>
							<p class="mt-0.5 text-xs text-muted-foreground">{issue.detail}</p>
						</li>
					{/each}
				</ul>
			</section>

			<hr />

			<section class="space-y-3">
				<h2 class="flex items-center gap-2 text-base font-semibold">
					<Sparkles class="size-4 text-primary" /> What’s new
				</h2>
				{#each WHATS_NEW as v (v.version)}
					<div class="space-y-1.5">
						<div class="text-sm font-semibold">v{v.version}</div>
						<ul class="list-disc space-y-1 pl-5 text-sm text-muted-foreground">
							{#each v.items as item (item)}<li>{item}</li>{/each}
						</ul>
					</div>
				{/each}
			</section>
		</div>
	</div>
</div>
