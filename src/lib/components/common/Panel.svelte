<!-- A titled card section. `actions` renders on the right of the title row. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { cn } from '#lib/utils.js';

	type Props = {
		title?: string;
		description?: string;
		actions?: Snippet;
		children?: Snippet;
		class?: string;
	};
	let { title, description, actions, children, class: className }: Props = $props();
</script>

<section class={cn('rounded-lg border bg-card p-5 text-card-foreground', className)}>
	{#if title || actions}
		<div class="mb-4 flex items-start justify-between gap-4">
			<div>
				{#if title}<h2 class="text-base font-semibold">{title}</h2>{/if}
				{#if description}<p class="mt-0.5 text-sm text-muted-foreground">{description}</p>{/if}
			</div>
			{#if actions}<div class="flex items-center gap-2">{@render actions()}</div>{/if}
		</div>
	{/if}
	{@render children?.()}
</section>
