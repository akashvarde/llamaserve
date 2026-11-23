// Typed wrapper around the Rust `get_hardware_info` command.
// Pages call this, never `invoke` directly. Mirrors src-tauri/src/hardware/mod.rs.
import { invoke } from '@tauri-apps/api/core';

export type GpuInfo = {
	name: string | null;
	vramTotalBytes: number | null;
};

export type HardwareInfo = {
	cpu: string | null;
	cpuThreads: number | null;
	ramTotalBytes: number | null;
	gpus: GpuInfo[];
	driverVersion: string | null;
	cudaVersion: string | null;
};

/** Returns null if the backend can't be reached (e.g. running `npm run dev` in a browser). Never throws. */
export async function getHardwareInfo(): Promise<HardwareInfo | null> {
	try {
		return await invoke<HardwareInfo>('get_hardware_info');
	} catch (err) {
		console.error('get_hardware_info failed:', err);
		return null;
	}
}
