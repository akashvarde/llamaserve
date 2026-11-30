// Single app-wide state: settings, presets, runtimes, scanned models + step statuses.
// Every mutation goes through a method here, which also persists to disk.
import * as api from '#lib/api/backend.js';
import { getHardwareInfo, type HardwareInfo } from '#lib/api/hardware.js';
import { applyTheme } from '#lib/themes.js';
import {
	defaultSettings,
	isRunning,
	stoppedState,
	type LastLaunch,
	type LogLine,
	type ModelFile,
	type PlanLine,
	type Preset,
	type RunRequest,
	type RuntimeInfo,
	type ServerState,
	type Settings
} from '#lib/api/types.js';

const MAX_CONSOLE_LINES = 3000;

/** One console row: dry-run checks (info/ok/warn/error) or process output (out/err/app). */
export type ConsoleLine = { tone: PlanLine['level'] | LogLine['stream']; text: string };

const SAVE_DEBOUNCE_MS = 300;

/** Port must be 1..65535, ctx a positive integer; anything else is cleaned before saving. */
function sanitize(s: Settings): Settings {
	const port = Number(s.server.port);
	const ctx = Number(s.run.ctxSize);
	return {
		...s,
		server: { ...s.server, port: Number.isInteger(port) && port > 0 && port < 65536 ? port : 0 },
		run: { ...s.run, ctxSize: Number.isInteger(ctx) && ctx > 0 ? ctx : null }
	};
}

class AppState {
	ready = $state(false);
	dataDir = $state('');
	/** 'windows' | 'macos' | 'linux' ('' outside Tauri). Picks the title bar style. */
	platform = $state('');
	saveError = $state<string | null>(null);

	settings = $state<Settings>(defaultSettings());
	presets = $state<Preset[]>([]);
	runtimeInfo = $state<Record<string, RuntimeInfo>>({});
	/** llama.cpp commands found on PATH that are not added yet (shown as "Found · Use this"). */
	installedRuntimes = $state<RuntimeInfo[]>([]);
	models = $state<ModelFile[]>([]);
	scanning = $state(false);

	server = $state<ServerState>(stoppedState());
	consoleLines = $state<ConsoleLine[]>([]);
	busy = $state(false);
	/** Launch waiting to reach Ready before it becomes settings.lastLaunch. */
	#pendingLaunch: LastLaunch | null = null;
	/** Detected hardware (null until loaded, or outside Tauri). */
	hardware = $state<HardwareInfo | null>(null);
	/** Setup guide popup: opens by itself on the very first launch only; the header "Guide" button reopens it. */
	guideOpen = $state(false);
	/** "Help us improve" popup (header button). */
	helpOpen = $state(false);

	#saveTimer: ReturnType<typeof setTimeout> | undefined;

	// ---------- step statuses ----------

	get activeRuntime(): RuntimeInfo | null {
		const f = this.settings.activeRuntime;
		return f ? (this.runtimeInfo[f] ?? null) : null;
	}
	get runtimeOk() {
		return !!this.activeRuntime?.exe;
	}
	get selectedModel(): ModelFile | null {
		return this.models.find((m) => m.path === this.settings.selectedModel) ?? null;
	}
	get modelOk() {
		return !!this.selectedModel;
	}
	get serverOk() {
		const { host, port } = this.settings.server;
		return host.trim().length > 0 && Number.isInteger(port) && port > 0 && port < 65536;
	}
	get runOk() {
		return this.runtimeOk && this.modelOk && this.serverOk;
	}
	/** Hardware loaded and no NVIDIA GPU found (AMD/Intel/integrated aren't detected yet). */
	get noNvidiaGpu() {
		return this.hardware !== null && this.hardware.gpus.length === 0;
	}
	get serverRunning() {
		return isRunning(this.server);
	}
	/** Built-in chat / API base, e.g. http://127.0.0.1:8080 (0.0.0.0 -> 127.0.0.1). */
	get serverUrl(): string | null {
		const { host, port } = this.server;
		if (!host || !port) return null;
		const h = host === '0.0.0.0' || host === '' ? '127.0.0.1' : host;
		return `http://${h}:${port}`;
	}

	#commitLaunch() {
		if (!this.#pendingLaunch) return;
		this.settings.lastLaunch = this.#pendingLaunch;
		this.#pendingLaunch = null;
		this.save();
	}

	openChat() {
		if (this.serverUrl) void api.openExternal(this.serverUrl);
	}

	#onServerState(st: ServerState) {
		const becameReady = this.server.phase !== 'ready' && st.phase === 'ready';
		this.server = st;
		if (st.phase === 'ready') this.#commitLaunch();
		else if (!isRunning(st)) this.#pendingLaunch = null;
		if (becameReady && !this.settings.noAutoOpenChat) this.openChat();
	}
	/** Favorites first, then alphabetical (scan already sorts by name). */
	get modelsSorted(): ModelFile[] {
		const fav = new Set(this.settings.favorites);
		return [...this.models].sort((a, b) => Number(fav.has(b.path)) - Number(fav.has(a.path)));
	}

	// ---------- lifecycle ----------

	async init() {
		const [settings, presets, dataDir, platform] = await Promise.all([
			api.loadSettings(),
			api.loadPresets(),
			api.getDataDir(),
			api.getPlatform()
		]);
		this.platform = platform;
		this.settings = settings;
		this.settings.theme = applyTheme(settings.theme);
		this.presets = presets;
		this.dataDir = dataDir;
		// App-lifetime subscription, never unsubscribed.
		await api.onServerEvents({
			log: (l) => this.#print({ tone: l.stream, text: l.line }),
			state: (st) => this.#onServerState(st)
		});
		this.server = await api.getServerState();
		const [hardware] = await Promise.all([
			getHardwareInfo(),
			this.refreshRuntimes(),
			this.rescan()
		]);
		this.hardware = hardware;
		// GPU detection is NVIDIA-only for now. With no NVIDIA GPU (integrated graphics, or none),
		// start with GPU off until the first launch; after that the user's choice always stands.
		if (this.noNvidiaGpu && !this.settings.launchedOnce && this.settings.run.gpu) {
			this.settings.run.gpu = false;
			this.save();
		}
		this.ready = true;
		// First launch only: shown once, never again by itself (the Guide button reopens it).
		if (!this.settings.guideDismissed) {
			this.guideOpen = true;
			this.settings.guideDismissed = true;
			this.save();
		}
	}

	/** Debounced so typing in a field doesn't write the file on every keystroke. */
	save() {
		clearTimeout(this.#saveTimer);
		this.#saveTimer = setTimeout(() => void this.#saveSettings(), SAVE_DEBOUNCE_MS);
	}

	async #saveSettings() {
		try {
			await api.saveSettings(sanitize($state.snapshot(this.settings)));
			this.saveError = null;
		} catch (err) {
			this.saveError = String(err);
			console.error('save_settings failed:', err);
		}
	}

	async #savePresets() {
		try {
			await api.savePresets($state.snapshot(this.presets));
			this.saveError = null;
		} catch (err) {
			this.saveError = String(err);
		}
	}

	// ---------- look & guide ----------

	setTheme(id: string) {
		this.settings.theme = applyTheme(id);
		this.save();
	}

	openGuide() {
		this.guideOpen = true;
	}

	closeGuide() {
		this.guideOpen = false;
	}

	// ---------- runtime ----------

	async refreshRuntimes() {
		const infos = await Promise.all(this.settings.runtimes.map((f) => api.inspectRuntime(f)));
		this.runtimeInfo = Object.fromEntries(infos.map((i) => [i.folder, i]));
	}

	/** Looks for `llama-server` / `llama` on PATH. Called by the llama.cpp page and the guide. */
	async findInstalledRuntimes() {
		const found = await api.findInstalledRuntimes();
		this.installedRuntimes = found.filter((r) => !this.settings.runtimes.includes(r.folder));
	}

	/** Adds a found PATH command and makes it active. */
	useInstalledRuntime(info: RuntimeInfo) {
		if (!this.settings.runtimes.includes(info.folder)) this.settings.runtimes.push(info.folder);
		this.runtimeInfo[info.folder] = info;
		this.settings.activeRuntime = info.folder;
		this.installedRuntimes = this.installedRuntimes.filter((r) => r.folder !== info.folder);
		this.save();
	}

	async addRuntime(folder: string) {
		if (!this.settings.runtimes.includes(folder)) this.settings.runtimes.push(folder);
		const info = await api.inspectRuntime(folder);
		this.runtimeInfo[folder] = info;
		if (info.exe && !this.runtimeOk) this.settings.activeRuntime = folder;
		this.save();
	}

	removeRuntime(folder: string) {
		this.settings.runtimes = this.settings.runtimes.filter((f) => f !== folder);
		delete this.runtimeInfo[folder];
		if (this.settings.activeRuntime === folder) this.settings.activeRuntime = null;
		this.save();
		// A removed PATH command can be offered again.
		void this.findInstalledRuntimes();
	}

	setActiveRuntime(folder: string) {
		this.settings.activeRuntime = folder;
		this.save();
	}

	// ---------- models ----------

	async rescan() {
		this.scanning = true;
		this.models = await api.scanModels($state.snapshot(this.settings.modelDirs));
		this.scanning = false;
	}

	async addModelDir(dir: string) {
		if (!this.settings.modelDirs.includes(dir)) this.settings.modelDirs.push(dir);
		this.save();
		await this.rescan();
	}

	async removeModelDir(dir: string) {
		this.settings.modelDirs = this.settings.modelDirs.filter((d) => d !== dir);
		this.save();
		await this.rescan();
	}

	toggleFavorite(path: string) {
		const favs = this.settings.favorites;
		this.settings.favorites = favs.includes(path)
			? favs.filter((p) => p !== path)
			: [...favs, path];
		this.save();
	}

	selectModel(path: string | null) {
		this.settings.selectedModel = path;
		this.save();
	}

	// ---------- presets ----------

	savePreset(name: string): Preset | null {
		const model = this.settings.selectedModel;
		if (!model || !name.trim()) return null;
		const run = sanitize($state.snapshot(this.settings)).run;
		const preset: Preset = { id: crypto.randomUUID(), name: name.trim(), model, ...run };
		this.presets.push(preset);
		void this.#savePresets();
		return preset;
	}

	applyPreset(p: Preset) {
		this.settings.selectedModel = p.model;
		// Older presets may lack the newer fields.
		this.settings.run = {
			ctxSize: p.ctxSize,
			gpu: p.gpu,
			extraArgs: p.extraArgs,
			mmproj: p.mmproj ?? '',
			templateFile: p.templateFile ?? ''
		};
		this.save();
	}

	/** Preset whose settings match exactly, else the model's name. */
	#launchName(s: Settings): string {
		const r = s.run;
		const p = this.presets.find(
			(p) =>
				p.model === s.selectedModel &&
				p.ctxSize === r.ctxSize &&
				p.gpu === r.gpu &&
				p.extraArgs === r.extraArgs &&
				(p.mmproj ?? '') === r.mmproj &&
				(p.templateFile ?? '') === r.templateFile
		);
		if (p) return p.name;
		const m = this.models.find((m) => m.path === s.selectedModel);
		return m?.name ?? s.selectedModel?.split(/[\\/]/).pop() ?? 'Model';
	}

	/** Puts the last launch's model, run settings and port back into the form. */
	loadLastLaunch() {
		const l = this.settings.lastLaunch;
		if (!l) return;
		this.settings.selectedModel = l.model;
		this.settings.run = {
			ctxSize: l.ctxSize,
			gpu: l.gpu,
			extraArgs: l.extraArgs,
			mmproj: l.mmproj ?? '',
			templateFile: l.templateFile ?? ''
		};
		if (l.port) this.settings.server.port = l.port;
		this.save();
	}

	async startLastLaunch() {
		this.loadLastLaunch();
		await this.start();
	}

	deletePreset(id: string) {
		this.presets = this.presets.filter((p) => p.id !== id);
		void this.#savePresets();
	}

	// ---------- run ----------

	#request(): RunRequest {
		const s = sanitize($state.snapshot(this.settings));
		return {
			runtimeFolder: s.activeRuntime,
			model: s.selectedModel,
			host: s.server.host,
			port: s.server.port,
			serverExtraArgs: s.server.extraArgs,
			ctxSize: s.run.ctxSize,
			gpu: s.run.gpu,
			runExtraArgs: s.run.extraArgs,
			mmproj: s.run.mmproj,
			templateFile: s.run.templateFile
		};
	}

	#print(...lines: ConsoleLine[]) {
		this.consoleLines.push(...lines);
		const extra = this.consoleLines.length - MAX_CONSOLE_LINES;
		if (extra > 0) this.consoleLines.splice(0, extra);
	}

	clearConsole() {
		this.consoleLines = [];
	}

	/** Dry run: print the checks, start nothing. */
	async check() {
		this.busy = true;
		const plan = await api.planRun(this.#request());
		this.#print(
			{ tone: 'app', text: '--- dry run ---' },
			...plan.lines.map((l) => ({ tone: l.level, text: l.text }))
		);
		this.busy = false;
	}

	async start() {
		if (this.serverRunning) return;
		this.busy = true;
		this.consoleLines = [];
		const snap = sanitize($state.snapshot(this.settings));
		const res = await api.startServer(this.#request());
		// Process output may already have arrived while starting: checks go on top.
		this.consoleLines.unshift(
			...res.plan.lines.map((l): ConsoleLine => ({ tone: l.level, text: l.text }))
		);
		if (res.error) {
			this.#print({ tone: 'error', text: res.error });
		} else {
			// Remembered once the server reaches Ready (see #onServerState).
			if (snap.selectedModel) {
				this.#pendingLaunch = {
					name: this.#launchName(snap),
					model: snap.selectedModel,
					port: snap.server.port,
					...snap.run
				};
			}
			if (!this.settings.launchedOnce) {
				this.settings.launchedOnce = true;
				this.save();
			}
		}
		this.server = res.state;
		// A tiny model can reach Ready before startServer returns.
		if (this.server.phase === 'ready') this.#commitLaunch();
		this.busy = false;
	}

	async stop() {
		this.busy = true;
		this.server = await api.stopServer();
		this.busy = false;
	}
}

export const app = new AppState();
