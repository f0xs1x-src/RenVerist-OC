import { GPU_BASE_MAX_KHZ, GPU_MAX_KHZ, GPU_MIN_KHZ, PRESETS } from "../config/constants";
import { readModuleInfo, revertConfig, writeConfig } from "../services/device";
import { gpuAutoVolt, restoreOc, runApplyJob } from "../services/oc";
import type { BusyKind, ConfigMap, ParamState, PickerKind } from "../types";
import { createStore } from "../utils/createStore";
import { advancedStore, syncAdvancedPresets } from "./advanced";
import {
  errorText,
  getParam,
  gkKhzFromInput,
  parseIni,
  sanitizeGpuInput,
  worstCaseGpuVolt,
} from "../utils/format";
import { showToast } from "./toast";

export interface DeviceState {
  live: boolean;
  ready: boolean;
  loaded: boolean;
  version: string;
  rebootRequired: boolean;
  params: ParamState;
  cfg: ConfigMap;
  gpuInput: string;
  gpuRaw: number;
  gpuBusy: BusyKind;
  cpuBusy: BusyKind;
  autoGpu: boolean;
  autoCpu: boolean;
  littleKhz: number;
  bigKhz: number;
}

const emptyParams: ParamState = {
  gpu_oc_result: "",
  cpu_oc_result: "",
  gpu_target_khz: "",
  gpu_target_volt: "",
  cpu_little_target_khz: "",
  cpu_big_target_khz: "",
  cpu_volt_write_enable: "",
  cpu_volt_follow: "",
  live_gpu_max_khz: "",
  live_cpu_little_max_khz: "",
  live_cpu_big_max_khz: "",
};

export const deviceStore = createStore<DeviceState>({
  live: false,
  ready: false,
  loaded: false,
  version: "",
  rebootRequired: false,
  params: emptyParams,
  cfg: {},
  gpuInput: "",
  gpuRaw: 0,
  gpuBusy: null,
  cpuBusy: null,
  autoGpu: false,
  autoCpu: false,
  littleKhz: 2100000,
  bigKhz: 2300000,
});

let gpuVoltSeq = 0;
let gpuDebounce = 0;
let lastGpuInfo = "";

function gpuMaxKhz(): number {
  return advancedStore.get().enabled ? GPU_MAX_KHZ : GPU_BASE_MAX_KHZ;
}

function normalizePreset(kind: Exclude<PickerKind, "gpu">, value: unknown): number {
  const numeric = +value;
  const list = PRESETS[kind];
  const match = list.find((option) => option.val === numeric);
  return (match || list[0]).val;
}

function highestBasic(kind: PickerKind): number {
  return Math.max(...PRESETS[kind].filter((opt) => !opt.advanced).map((opt) => opt.val));
}

// Advanced off: pull hidden (advanced-only) selections back to the highest basic preset.
function clampCpu(kind: Exclude<PickerKind, "gpu">, khz: number): number {
  return advancedStore.get().enabled ? khz : Math.min(khz, highestBasic(kind));
}

export async function clampToBasicPresets(): Promise<void> {
  const state = deviceStore.get();
  if (!state.ready || advancedStore.get().enabled) return;

  const gpuOver = gkKhzFromInput(state.gpuInput) > GPU_BASE_MAX_KHZ;
  window.clearTimeout(gpuDebounce);
  deviceStore.set({
    gpuInput: gpuOver ? String(GPU_BASE_MAX_KHZ / 1000) : state.gpuInput,
    littleKhz: clampCpu("little", state.littleKhz),
    bigKhz: clampCpu("big", state.bigKhz),
  });
  if (gpuOver) await refreshGpuVolt();
}

export async function refreshGpuVolt(): Promise<void> {
  const seq = ++gpuVoltSeq;
  const khz = gkKhzFromInput(deviceStore.get().gpuInput);
  let volt: number | null = null;

  if (khz >= GPU_MIN_KHZ) {
    const result = await gpuAutoVolt(khz);
    if (seq !== gpuVoltSeq) return;
    lastGpuInfo = result.info;
    volt = result.volt;
  } else if (seq !== gpuVoltSeq) {
    return;
  }

  if (volt) {
    deviceStore.set({ gpuRaw: volt });
    return;
  }

  const wc = worstCaseGpuVolt(khz);
  const cfg = deviceStore.get().cfg;
  deviceStore.set({
    gpuRaw: Math.max(+cfg.GPU_TARGET_VOLT || 0, wc),
  });
  showToast(
    "Auto voltage failed" + (lastGpuInfo ? ": " + lastGpuInfo : "") + " - showing worst-case value",
    "warn"
  );
}

export async function loadDevice(): Promise<void> {
  const { prop, config, params, rebootRequired } = await readModuleInfo();
  const live = deviceStore.get().live;
  const cfg = parseIni(config);
  const version = getParam("version", prop) || "-";
  const loaded = Boolean(params.gpu_oc_result || params.cpu_oc_result);
  if (config) syncAdvancedPresets(cfg.ADVANCED_PRESETS === "1");
  // The boot script needs AUTO_APPLY as well as the per-side switch.
  const autoApply = cfg.AUTO_APPLY === "1";
  const autoGpu = autoApply && cfg.AUTO_GPU === "1";
  const autoCpu = autoApply && cfg.AUTO_CPU === "1";
  const gpuKhz = +cfg.GPU_TARGET_KHZ || +params.gpu_target_khz || 1100000;
  const gpuInput = String(Math.round(Math.min(gpuKhz, gpuMaxKhz()) / 1000));
  const gpuRaw = Number(cfg.GPU_TARGET_VOLT || params.gpu_target_volt || 85000);
  const littleKhz = clampCpu("little", normalizePreset("little", cfg.CPU_LITTLE_TARGET_KHZ || params.cpu_little_target_khz || 2100000));
  const bigKhz = clampCpu("big", normalizePreset("big", cfg.CPU_BIG_TARGET_KHZ || params.cpu_big_target_khz || 2300000));

  deviceStore.set({
    live,
    ready: true,
    loaded,
    version,
    rebootRequired,
    params,
    cfg,
    gpuInput,
    gpuRaw,
    autoGpu,
    autoCpu,
    littleKhz,
    bigKhz,
  });
  await refreshGpuVolt();
}

export function setGpuInput(raw: string): string {
  const value = sanitizeGpuInput(raw, gpuMaxKhz());
  deviceStore.set({ gpuInput: value });
  window.clearTimeout(gpuDebounce);
  if (value.length === 4 && +value >= GPU_MIN_KHZ / 1000) {
    gpuDebounce = window.setTimeout(() => {
      void refreshGpuVolt();
    }, 250);
  }
  return value;
}

export function commitGpuInput(raw: string): string {
  let value = sanitizeGpuInput(raw, gpuMaxKhz());
  if (value !== "" && +value < GPU_MIN_KHZ / 1000) value = String(GPU_MIN_KHZ / 1000);
  deviceStore.set({ gpuInput: value });
  window.clearTimeout(gpuDebounce);
  void refreshGpuVolt();
  return value;
}

export async function selectGpuPreset(val: number, label: string): Promise<void> {
  if (val > gpuMaxKhz()) {
    showToast("Enable Advanced menu preset for GPU above 1.6 GHz", "warn");
    return;
  }
  deviceStore.set({ gpuInput: String(Math.round(val / 1000)) });
  showToast(`GPU preset ${label} selected`, "ok");
  await refreshGpuVolt();
}

export function selectCpuPreset(kind: Exclude<PickerKind, "gpu">, val: number, label: string): void {
  if (kind === "little") deviceStore.set({ littleKhz: normalizePreset("little", val) });
  else deviceStore.set({ bigKhz: normalizePreset("big", val) });
  showToast(`${kind === "little" ? "Little" : "Big"} set to ${label}`, "ok");
}

async function setBootApply(autoGpu: boolean, autoCpu: boolean): Promise<void> {
  const flags = {
    AUTO_APPLY: autoGpu || autoCpu ? "1" : "0",
    AUTO_GPU: autoGpu ? "1" : "0",
    AUTO_CPU: autoCpu ? "1" : "0",
  };
  deviceStore.set({ autoGpu, autoCpu, cfg: { ...deviceStore.get().cfg, ...flags } });
  await writeConfig(flags);
}

export async function toggleAutoGpu(): Promise<void> {
  const { autoGpu, autoCpu } = deviceStore.get();
  showToast(autoGpu ? "GPU auto boot disabled" : "GPU auto boot enabled", "info");
  await setBootApply(!autoGpu, autoCpu);
}

export async function toggleAutoCpu(): Promise<void> {
  const { autoGpu, autoCpu } = deviceStore.get();
  showToast(autoCpu ? "CPU auto boot disabled" : "CPU auto boot enabled", "info");
  await setBootApply(autoGpu, !autoCpu);
}

async function runBusy(
  kind: "gpu" | "cpu",
  action: "apply" | "restore",
  startup: string,
  fn: () => Promise<void>
): Promise<void> {
  if (kind === "gpu" && deviceStore.get().gpuBusy) return;
  if (kind === "cpu" && deviceStore.get().cpuBusy) return;

  if (kind === "gpu") deviceStore.set({ gpuBusy: action });
  else deviceStore.set({ cpuBusy: action });
  showToast(startup, "info");
  try {
    await fn();
  } catch (err) {
    showToast("Failed: " + errorText(err), "warn");
  } finally {
    if (kind === "gpu") deviceStore.set({ gpuBusy: null });
    else deviceStore.set({ cpuBusy: null });
  }
}

export async function applyGpu(): Promise<void> {
  if (!deviceStore.get().live) {
    showToast("Root access unavailable", "warn");
    return;
  }
  await runBusy("gpu", "apply", "Applying GPU.", async () => {
    const state = deviceStore.get();
    const khz = gkKhzFromInput(state.gpuInput);
    const maxKhz = gpuMaxKhz();
    if (!khz || khz < GPU_MIN_KHZ || khz > maxKhz) {
      showToast(
        khz > maxKhz && !advancedStore.get().enabled
          ? "Enable Advanced menu preset for GPU above 1.6 GHz"
          : `Target must be between ${GPU_MIN_KHZ / 1000} and ${maxKhz / 1000} MHz`,
        "warn"
      );
      return;
    }
    deviceStore.set({ gpuInput: String(Math.round(khz / 1000)) });
    const result = await gpuAutoVolt(khz);
    if (!result.volt) {
      showToast("Auto voltage unavailable", "warn");
      return;
    }
    deviceStore.set({ gpuRaw: result.volt });
    const prev = {
      GPU_TARGET_KHZ: state.cfg.GPU_TARGET_KHZ,
      GPU_VOLT_AUTO: state.cfg.GPU_VOLT_AUTO,
      GPU_TARGET_VOLT: state.cfg.GPU_TARGET_VOLT,
      GPU_TARGET_VSRAM: state.cfg.GPU_TARGET_VSRAM,
    };
    await writeConfig({
      GPU_TARGET_KHZ: khz,
      GPU_VOLT_AUTO: 1,
      GPU_TARGET_VOLT: result.volt,
      GPU_TARGET_VSRAM: 0,
    });
    const response = await runApplyJob("gpu");
    if (response.e !== 0 || !response.o.startsWith("OK")) {
      await revertConfig(prev);
      throw new Error(response.o || "GPU OC failed");
    }
    showToast(response.o || "GPU OC applied", "ok");
    await loadDevice();
  });
}

export async function restoreGpu(): Promise<void> {
  if (!deviceStore.get().live) {
    showToast("Root access unavailable", "warn");
    return;
  }
  await runBusy("gpu", "restore", "Restoring GPU.", async () => {
    const response = await restoreOc("gpu");
    showToast(response.o.trim() || "GPU restored to stock", "ok");
    await loadDevice();
  });
}

export async function applyCpu(): Promise<void> {
  if (!deviceStore.get().live) {
    showToast("Root access unavailable", "warn");
    return;
  }
  await runBusy("cpu", "apply", "Applying CPU.", async () => {
    const state = deviceStore.get();
    const ll = state.littleKhz || 0;
    const bb = state.bigKhz || 0;
    if (!advancedStore.get().enabled && (ll > 2600000 || bb > 2500000)) {
      showToast(
        "Enable Advanced menu preset for CPU above little 2.6 GHz or big 2.5 GHz",
        "warn"
      );
      return;
    }
    const prev = {
      CPU_LITTLE_TARGET_KHZ: state.cfg.CPU_LITTLE_TARGET_KHZ,
      CPU_BIG_TARGET_KHZ: state.cfg.CPU_BIG_TARGET_KHZ,
    };
    await writeConfig({
      CPU_LITTLE_TARGET_KHZ: ll,
      CPU_BIG_TARGET_KHZ: bb,
      CPU_VOLT_AUTO: 1,
      CPU_VOLT_WRITE_ENABLE: 0,
    });
    const response = await runApplyJob("cpu");
    if (response.e !== 0 || !response.o.startsWith("OK")) {
      await revertConfig(prev);
      throw new Error(response.o || "CPU OC failed");
    }
    showToast(response.o || "CPU OC applied", "ok");
    await loadDevice();
  });
}

export async function restoreCpu(): Promise<void> {
  if (!deviceStore.get().live) {
    showToast("Root access unavailable", "warn");
    return;
  }
  await runBusy("cpu", "restore", "Restoring CPU.", async () => {
    const response = await restoreOc("cpu");
    showToast(response.o.trim() || "CPU restored to stock", "ok");
    await loadDevice();
  });
}
