import { ADVANCED_PRESETS_KEY } from "../config/constants";
import { writeConfig } from "../services/device";
import { createStore } from "../utils/createStore";
import { lsGet, lsSet } from "../utils/storage";

export const advancedStore = createStore<{ enabled: boolean }>({
  enabled: lsGet(ADVANCED_PRESETS_KEY) === "1",
});

// Mirrors the value in config.prop, which the boot script reads.
export function syncAdvancedPresets(enabled: boolean): void {
  advancedStore.set({ enabled });
  lsSet(ADVANCED_PRESETS_KEY, enabled ? "1" : "0");
}

export function setAdvancedPresets(enabled: boolean): void {
  syncAdvancedPresets(enabled);
  void writeConfig({ ADVANCED_PRESETS: enabled ? 1 : 0 });
}
