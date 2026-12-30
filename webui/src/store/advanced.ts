import { ADVANCED_PRESETS_KEY } from "../config/constants";
import { createStore } from "../utils/createStore";
import { lsGet, lsSet } from "../utils/storage";

export const advancedStore = createStore<{ enabled: boolean }>({
  enabled: lsGet(ADVANCED_PRESETS_KEY) === "1",
});

export function setAdvancedPresets(enabled: boolean): void {
  advancedStore.set({ enabled });
  lsSet(ADVANCED_PRESETS_KEY, enabled ? "1" : "0");
}
