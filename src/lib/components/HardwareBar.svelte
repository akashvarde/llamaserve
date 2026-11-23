<!--
  Section 1: one horizontal row of hardware facts.
  Any value the backend couldn't find shows as "missing"; nothing here can throw.
-->
<script lang="ts">
	import { onMount } from 'svelte';
	import { Cpu, MemoryStick, Monitor, Microchip, HardDrive, Zap } from '@lucide/svelte';
	import { getHardwareInfo, type HardwareInfo } from '#lib/api/hardware.js';
	import { formatBytes } from '#lib/format.js';

	let loading = $state(true);
	let info = $state<HardwareInfo | null>(null);

	onMount(async () => {
		info = await getHardwareInfo();
		loading = false;
	});

	// Join non-empty parts; null if nothing left (→ shows "missing").
	const join = (parts: (string | null | undefined)[]) => {
		const kept = parts.filter((p): p is string => !!p);
		return kept.length ? kept.join(' + ') : null;
	};

	let items = $derived([
		{
			label: 'CPU',
			icon: Cpu,
			value: info?.cpu ?? null,
			sub: info?.cpuThreads ? `${info.cpuThreads} threads` : null
		},
		{ label: 'RAM', icon: MemoryStick, value: formatBytes(info?.ramTotalBytes), sub: 'total' },
		{ label: 'GPU', icon: Monitor, value: join(info?.gpus.map((g) => g.name) ?? []), sub: null },
		{
			label: 'VRAM',
			icon: Microchip,
			value: join(info?.gpus.map((g) => formatBytes(g.vramTotalBytes)) ?? []),
			sub: null
		},
		{ label: 'Driver', icon: HardDrive, value: info?.driverVersion ?? null, sub: 'NVIDIA' },
		{ label: 'CUDA', icon: Zap, value: info?.cudaVersion ?? null, sub: 'driver max' }
	]);
</script>

<section aria-label="Hardware" class="grid grid-cols-3 gap-3 xl:grid-cols-6">
	{#each items as item (item.label)}
		<div class="flex min-w-0 items-center gap-3 rounded-lg border bg-card px-4 py-3">
			<div class="flex size-9 shrink-0 items-center justify-center rounded-md bg-accent">
				<item.icon class="size-4 text-muted-foreground" />
			</div>
			<div class="min-w-0">
				<div class="text-xs text-muted-foreground">{item.label}</div>
				{#if loading}
					<div class="text-sm text-muted-foreground">…</div>
				{:else if item.value}
					<div class="truncate text-sm font-semibold" title={item.value}>{item.value}</div>
					{#if item.sub}<div class="truncate text-xs text-muted-foreground">{item.sub}</div>{/if}
				{:else}
					<div class="text-sm font-semibold text-warning">missing</div>
				{/if}
			</div>
		</div>
	{/each}
</section>
