import { GPU_BASE_MAX_KHZ, GPU_MAX_KHZ, OC_STATUS } from "../config/constants";
import { useStore } from "../hooks/useStore";
import { useI18n } from "../i18n";
import { advancedStore } from "../store/advanced";
import {
  applyCpu,
  applyGpu,
  commitGpuInput,
  deviceStore,
  restoreCpu,
  restoreGpu,
  setGpuInput,
  toggleAutoCpu,
  toggleAutoGpu,
} from "../store/device";
import { openPicker, pickerStore } from "../store/picker";
import {
  cpuPresetLabel,
  fmtCpu,
  fmtGpu,
  getOcClockStatus,
  getOcCpuStatus,
  gkKhzFromInput,
  gpuPresetLabel,
} from "../utils/format";

function BusyContent() {
  const t = useI18n();
  return (
    <>
      <span class="btn-label">{t("oc.applying")}</span>
      <span class="btn-spinner" aria-hidden="true"></span>
    </>
  );
}

export function OcTab() {
  const t = useI18n();
  const state = useStore(deviceStore);
  const advanced = useStore(advancedStore);
  const { kind } = useStore(pickerStore);
  const ready = state.ready;
  const gpuMaxMhz = (advanced.enabled ? GPU_MAX_KHZ : GPU_BASE_MAX_KHZ) / 1000;
  const gpuKhz = ready ? gkKhzFromInput(state.gpuInput) : 1100000;
  const gpuLabel = gpuPresetLabel(gpuKhz);
  const littleLabel = cpuPresetLabel("little", state.littleKhz);
  const bigLabel = cpuPresetLabel("big", state.bigKhz);
  const gpuLiveKhz = Number(state.params.live_gpu_max_khz) || 0;
  const littleLiveKhz = Number(state.params.live_cpu_little_max_khz) || 0;
  const bigLiveKhz = Number(state.params.live_cpu_big_max_khz) || 0;
  const gpuPill = ready
    ? OC_STATUS[getOcClockStatus("gpu", gpuLiveKhz, state.params.gpu_oc_result)]
    : { key: null, className: "pill" };
  const cpuPill = ready
    ? OC_STATUS[getOcCpuStatus(littleLiveKhz, bigLiveKhz, state.params.cpu_oc_result)]
    : { key: null, className: "pill" };
  const gpuPillText = gpuPill.key ? t(gpuPill.key) : "-";
  const cpuPillText = cpuPill.key ? t(cpuPill.key) : "-";
  const gpuReadout = ready ? fmtGpu(state.params.gpu_oc_result) : t("oc.reading");
  const cpuReadout = ready ? fmtCpu(state.params.cpu_oc_result) : t("oc.reading");

  return (
    <>
      <div class="card gpu">
        <div class="chead">
          <h2><span class="dot"></span> {t("oc.gpuOverclock")}</h2>
          <span class={gpuPill.className} id="gpuPill">{gpuPillText}</span>
        </div>
        <div class="readout" id="gpuReadout">{gpuReadout}</div>

        <div class="switch-row">
          <span>{t("oc.applyOnBoot")}</span>
          <button
            class="tg"
            id="autoGpu"
            role="switch"
            aria-checked={state.autoGpu ? "true" : "false"}
            onClick={() => { void toggleAutoGpu(); }}
          ></button>
        </div>

        <div class="row">
          <label>{t("oc.validatedPresets")}</label>
          <button
            type="button"
            class={"picker-btn gpu-pick" + (kind === "gpu" ? " open" : "")}
            id="btnPickGpuPreset"
            data-value={String(gpuKhz)}
            onClick={() => openPicker("gpu")}
          >
            <span id="txtGpuPreset">{gpuLabel}</span>
            <svg viewBox="0 0 24 24"><path d="M7 10l5 5 5-5z" /></svg>
          </button>
        </div>

        <div class="row">
          <label for="gk">{t("oc.targetMhz")}</label>
          <input
            type="text"
            id="gk"
            inputMode="numeric"
            pattern="[0-9]*"
            maxLength={4}
            autoComplete="off"
            placeholder={`1000 - ${gpuMaxMhz}`}
            value={state.gpuInput}
            onInput={(e) => {
              const el = e.currentTarget;
              el.value = setGpuInput(el.value);
            }}
            onChange={(e) => {
              const el = e.currentTarget;
              el.value = commitGpuInput(el.value);
            }}
          />
        </div>
        <div class="row">
          <label for="gv">{t("oc.voltageRaw")}</label>
          <input
            type="number"
            id="gv"
            readOnly
            step="625"
            min="50000"
            max="115000"
            value={state.gpuRaw ? String(state.gpuRaw) : ""}
          />
        </div>

        <div class="btns">
          <button
            class={"btn primary" + (state.gpuBusy === "apply" ? " busy" : "")}
            id="gpuApply"
            disabled={state.gpuBusy !== null}
            onClick={() => { void applyGpu(); }}
          >
            {state.gpuBusy === "apply" ? <BusyContent /> : t("oc.applyGpu")}
          </button>
          <button
            class={"btn ghost" + (state.gpuBusy === "restore" ? " busy" : "")}
            id="gpuRestore"
            disabled={state.gpuBusy !== null}
            onClick={() => { void restoreGpu(); }}
          >
            {state.gpuBusy === "restore" ? <BusyContent /> : t("oc.restoreStock")}
          </button>
        </div>
      </div>

      <div class="card cpu">
        <div class="chead">
          <h2><span class="dot"></span> {t("oc.cpuOverclock")}</h2>
          <span class={cpuPill.className} id="cpuPill">{cpuPillText}</span>
        </div>
        <div class="readout" id="cpuReadout">{cpuReadout}</div>

        <div class="switch-row">
          <span>{t("oc.applyOnBoot")}</span>
          <button
            class="tg"
            id="autoCpu"
            role="switch"
            aria-checked={state.autoCpu ? "true" : "false"}
            onClick={() => { void toggleAutoCpu(); }}
          ></button>
        </div>

        <div class="row">
          <label>{t("oc.littleCores")}</label>
          <button
            type="button"
            class={"picker-btn cpu-pick" + (kind === "little" ? " open" : "")}
            id="btnPickLittle"
            data-value={String(state.littleKhz)}
            onClick={() => openPicker("little")}
          >
            <span id="txtLittle">{littleLabel}</span>
            <svg viewBox="0 0 24 24"><path d="M7 10l5 5 5-5z" /></svg>
          </button>
        </div>
        <div class="row">
          <label>{t("oc.bigCores")}</label>
          <button
            type="button"
            class={"picker-btn cpu-pick" + (kind === "big" ? " open" : "")}
            id="btnPickBig"
            data-value={String(state.bigKhz)}
            onClick={() => openPicker("big")}
          >
            <span id="txtBig">{bigLabel}</span>
            <svg viewBox="0 0 24 24"><path d="M7 10l5 5 5-5z" /></svg>
          </button>
        </div>

        <div class="btns">
          <button
            class={"btn primary" + (state.cpuBusy === "apply" ? " busy" : "")}
            id="cpuApply"
            disabled={state.cpuBusy !== null}
            onClick={() => { void applyCpu(); }}
          >
            {state.cpuBusy === "apply" ? <BusyContent /> : t("oc.applyCpu")}
          </button>
          <button
            class={"btn ghost" + (state.cpuBusy === "restore" ? " busy" : "")}
            id="cpuRestore"
            disabled={state.cpuBusy !== null}
            onClick={() => { void restoreCpu(); }}
          >
            {state.cpuBusy === "restore" ? <BusyContent /> : t("oc.restoreStock")}
          </button>
        </div>
      </div>
    </>
  );
}
