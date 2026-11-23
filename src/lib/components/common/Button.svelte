<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils.js';

	type Props = HTMLButtonAttributes & {
		variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
		size?: 'sm' | 'md';
		children?: Snippet;
	};

	let {
		variant = 'secondary',
		size = 'md',
		type = 'button',
		class: className,
		children,
		...rest
	}: Props = $props();

	const variants = {
		primary: 'bg-primary text-primary-foreground hover:bg-primary/90',
		secondary: 'border bg-secondary text-secondary-foreground hover:bg-accent',
		ghost: 'text-muted-foreground hover:bg-accent hover:text-foreground',
		danger: 'text-muted-foreground hover:bg-destructive/15 hover:text-destructive'
	};
	const sizes = { sm: 'h-8 px-2.5 text-xs', md: 'h-9 px-3.5 text-sm' };
</script>

<button
	{type}
	class={cn(
		'inline-flex shrink-0 items-center justify-center gap-1.5 rounded-md font-medium transition-colors',
		'focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none',
		'disabled:pointer-events-none disabled:opacity-50',
		variants[variant],
		sizes[size],
		className
	)}
	{...rest}
>
	{@render children?.()}
</button>
