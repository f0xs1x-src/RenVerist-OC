import { useStore } from "../hooks/useStore";
import { useI18n } from "../i18n";
import { deviceStore } from "../store/device";
import { formatShortGHz } from "../utils/format";

export function StatusTab() {
  const t = useI18n();
  const state = useStore(deviceStore);
  const ready = state.ready;
  const params = state.params;
  const gpuKhz = Number(params.live_gpu_max_khz) || 0;
  const littleKhz = Number(params.live_cpu_little_max_khz) || 0;
  const bigKhz = Number(params.live_cpu_big_max_khz) || 0;

  const heroEnv = ready ? (state.live ? t("status.rootOk") : t("status.noRoot")) : t("status.checking");
  const heroState = ready
    ? (state.loaded ? t("status.moduleActive") : t("status.moduleInactive"))
    : t("status.loadingStatus");
  const heroSub = ready
    ? state.loaded
      ? t("status.subReady")
      : state.live
        ? t("status.subInactive")
        : t("status.subNoRoot")
    : t("status.subLoading");
  const infoVer = ready ? "v" + state.version : "-";
  const infoRoot = ready ? (state.live ? t("status.granted") : t("status.denied")) : "-";
  const infoBoot = ready
    ? `${state.autoGpu ? t("status.on") : t("status.off")} / ${state.autoCpu ? t("status.on") : t("status.off")}`
    : "-";

  const gpuStatVal = ready && gpuKhz > 0 ? `${(gpuKhz / 1000).toFixed(0)} MHz` : "-";
  const cpuStatVal = ready && littleKhz > 0 && bigKhz > 0
    ? `${formatShortGHz(littleKhz)} / ${formatShortGHz(bigKhz)} GHz`
    : "-";

  return (
    <>
      <div class="card hero">
        <div class="hero-top">
          <span class="hero-badge" id="heroEnv">{heroEnv}</span>
        </div>
        <h2 id="heroState">{heroState}</h2>
        <p id="heroSub">{heroSub}</p>
        <div class={"reboot-banner" + (state.rebootRequired ? " show" : "")} id="rebootBanner">
          {t("status.rebootBanner")}
        </div>
      </div>

      <div class="stat-grid">
        <div class="stat-tile">
          <div class="stat-label"><span class="dot"></span> {t("status.gpuClock")}</div>
          <div class="stat-val" id="stGpuVal">{gpuStatVal}</div>
        </div>
        <div class="stat-tile">
          <div class="stat-label"><span class="dot" style={{ background: "var(--cpu)" }}></span> {t("status.cpuCluster")}</div>
          <div class="stat-val" id="stCpuVal">{cpuStatVal}</div>
        </div>
      </div>

      <div class="card">
        <div class="chead"><h2>{t("status.moduleInfo")}</h2></div>
        <div class="info-row"><span class="k">{t("status.moduleName")}</span><span class="v">RenVerist</span></div>
        <div class="info-row"><span class="k">{t("status.version")}</span><span class="v" id="infoVer">{infoVer}</span></div>
        <div class="info-row"><span class="k">{t("status.socTarget")}</span><span class="v">MediaTek MT6789 (Helio G99)</span></div>
        <div class="info-row"><span class="k">{t("status.rootAccess")}</span><span class="v" id="infoRoot">{infoRoot}</span></div>
        <div class="info-row"><span class="k">{t("status.bootAuto")}</span><span class="v" id="infoBoot">{infoBoot}</span></div>
      </div>
    </>
  );
}
