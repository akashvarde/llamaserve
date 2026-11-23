// Single app-wide state: settings, presets, runtimes, scanned models + step statuses.
// Every mutation goes through a method here, which also persists to disk.
import * as api from '#lib/api/backend.js';
import { applyTheme } from '#lib/themes.js';
import {
	defaultSettings,
	isRunning,
	stoppedState,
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
	saveError = $state<string | null>(null);

	settings = $state<Settings>(defaultSettings());
	presets = $state<Preset[]>([]);
	runtimeInfo = $state<Record<string, RuntimeInfo>>({});
	models = $state<ModelFile[]>([]);
	scanning = $state(false);

	server = $state<ServerState>(stoppedState());
	consoleLines = $state<ConsoleLine[]>([]);
	busy = $state(false);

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

	openChat() {
		if (this.serverUrl) void api.openExternal(this.serverUrl);
	}

	#onServerState(st: ServerState) {
		const becameReady = this.server.phase !== 'ready' && st.phase === 'ready';
		this.server = st;
		if (becameReady && !this.settings.noAutoOpenChat) this.openChat();
	}
	/** Favorites first, then alphabetical (scan already sorts by name). */
	get modelsSorted(): ModelFile[] {
		const fav = new Set(this.settings.favorites);
		return [...this.models].sort((a, b) => Number(fav.has(b.path)) - Number(fav.has(a.path)));
	}

	// ---------- lifecycle ----------

	async init() {
		const [settings, presets, dataDir] = await Promise.all([
			api.loadSettings(),
			api.loadPresets(),
			api.getDataDir()
		]);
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
		await Promise.all([this.refreshRuntimes(), this.rescan()]);
		this.ready = true;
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

	dismissGuide() {
		this.settings.guideDismissed = true;
		this.save();
	}

	showGuide() {
		this.settings.guideDismissed = false;
		this.save();
	}

	// ---------- runtime ----------

	async refreshRuntimes() {
		const infos = await Promise.all(this.settings.runtimes.map((f) => api.inspectRuntime(f)));
		this.runtimeInfo = Object.fromEntries(infos.map((i) => [i.folder, i]));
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

	savePreset(name: string) {
		const model = this.settings.selectedModel;
		if (!model || !name.trim()) return;
		const run = sanitize($state.snapshot(this.settings)).run;
		this.presets.push({ id: crypto.randomUUID(), name: name.trim(), model, ...run });
		void this.#savePresets();
	}

	applyPreset(p: Preset) {
		this.settings.selectedModel = p.model;
		// Older presets may lack the newer fields.
		this.settings.run = {
			ctxSize: p.ctxSize,
			gpu: p.gpu,
			extraArgs: p.extraArgs,
			mmproj: p.mmproj ?? '',
			templateMode: p.templateMode ?? 'model',
			templateText: p.templateText ?? '',
			templateFile: p.templateFile ?? ''
		};
		this.save();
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
			templateMode: s.run.templateMode,
			templateText: s.run.templateText,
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
		const res = await api.startServer(this.#request());
		// Process output may already have arrived while starting: checks go on top.
		this.consoleLines.unshift(
			...res.plan.lines.map((l): ConsoleLine => ({ tone: l.level, text: l.text }))
		);
		if (res.error) {
			this.#print({ tone: 'error', text: res.error });
		} else if (!this.settings.launchedOnce) {
			this.settings.launchedOnce = true;
			this.save();
		}
		this.server = res.state;
		this.busy = false;
	}

	async stop() {
		this.busy = true;
		this.server = await api.stopServer();
		this.busy = false;
	}
}

export const app = new AppState();
