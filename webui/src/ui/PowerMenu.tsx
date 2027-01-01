import { useStore } from "../hooks/useStore";
import { t, useI18n } from "../i18n";
import { runShell } from "../services/bridge";
import { closePower, navStore } from "../store/nav";
import { deviceStore } from "../store/device";
import { showToast } from "../store/toast";

export function PowerMenu() {
  useI18n();
  const { powerOpen } = useStore(navStore);

  const powerRun = async (labelKey: "power.rebooting" | "power.softRebooting", cmd: string) => {
    closePower();
    if (!deviceStore.get().live) {
      showToast(t("toast.rootUnavailable"), "warn");
      return;
    }
    showToast(t(labelKey) + ".", "ok");
    const r = await runShell(cmd, 15000);
    if (r && r.e > 0) {
      showToast(
        (r.o || "").trim().split("\n").pop() || t("power.commandFailed", { code: r.e }),
        "warn"
      );
    }
  };

  return (
    <div
      class={"power-bg" + (powerOpen ? " open" : "")}
      id="powerBg"
      onClick={(e) => {
        if (e.target === e.currentTarget) closePower();
      }}
    >
      <div class="power-menu" role="menu" aria-label={t("power.title")}>
        <button class="power-item" id="pwReboot" role="menuitem" onClick={() => powerRun("power.rebooting", "reboot")}>
          <svg width="22" height="22" viewBox="0 0 24 24">
            <path d="M12 5V2L8 6l4 4V7c3.3 0 6 2.7 6 6s-2.7 6-6 6-6-2.7-6-6H4c0 4.4 3.6 8 8 8s8-3.6 8-8-3.6-8-8-8z" />
          </svg>
          <span>{t("power.reboot")}</span>
        </button>
        <button class="power-item" id="pwSoft" role="menuitem" onClick={() => powerRun("power.softRebooting", "ksud soft-reboot")}>
          <svg width="22" height="22" viewBox="0 0 24 24">
            <path d="M12 5V1L7 6l5 5V7c3.31 0 6 2.69 6 6s-2.69 6-6 6-6-2.69-6-6H4c0 4.42 3.58 8 8 8s8-3.58 8-8-3.58-8-8-8z" />
          </svg>
          <span>{t("power.softReboot")}</span>
        </button>
      </div>
    </div>
  );
}
