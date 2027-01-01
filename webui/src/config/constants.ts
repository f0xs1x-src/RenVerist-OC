import type { TranslationKey } from "../i18n";
import type { AccentId, OcClockStatus, PickerKind, PresetOption, ThemeMode } from "../types";

export const MODULE_ID = "renverist-oc";
export const MODULES_ROOT = "/data/adb/modules";
export const PARAMS_PATH = "/sys/module/overclock_mt6789/parameters";
export const TAB_ORDER = ["tab-status", "tab-oc", "tab-settings"] as const;

export const LINKS = {
  repo: "https://github.com/f0xs1x-src/RenVerist-OC",
} as const;

export const GPU_MIN_KHZ = 1000000;
export const GPU_BASE_MAX_KHZ = 1600000;
export const GPU_MAX_KHZ = 1700000;
export const THEME_KEY = "oc_theme";
export const ACCENT_KEY = "oc_accent";
export const ADVANCED_PRESETS_KEY = "oc_advanced_presets";

export const THEMES: ThemeMode[] = ["light", "dark", "system"];

export const OC_CLOCK_TABLE = {
  gpu: {
    stock: 1003000,
    overclock: [1100000, 1200000, 1300000, 1400000, 1500000, 1600000, 1650000, 1700000],
  },
  little: {
    stock: 2000000,
    overclock: [2100000, 2200000, 2300000, 2400000, 2500000, 2600000, 2700000, 2800000],
  },
  big: {
    stock: 2200000,
    overclock: [2300000, 2400000, 2500000, 2550000],
  },
} as const;

export const OC_STATUS = {
  stock: { key: "oc.status.stock", className: "pill" },
  stockPreset: { key: "oc.status.stockPreset", className: "pill" },
  failed: { key: "oc.status.failed", className: "pill fail" },
  success: { key: "oc.status.success", className: "pill on" },
} as const satisfies Record<OcClockStatus, { key: TranslationKey; className: string }>;

export const ACCENTS: { id: AccentId; color: string }[] = [
  { id: "teal", color: "#2A9D8F" },
  { id: "blue", color: "#3B82F6" },
  { id: "purple", color: "#8B5CF6" },
  { id: "amber", color: "#E09132" },
  { id: "rose", color: "#E11D48" },
];

export const PRESETS: Record<PickerKind, PresetOption[]> = {
  gpu: [
    { val: 1100000, label: "1.1 GHz" },
    { val: 1200000, label: "1.2 GHz" },
    { val: 1300000, label: "1.3 GHz" },
    { val: 1400000, label: "1.4 GHz" },
    { val: 1500000, label: "1.5 GHz" },
    { val: 1600000, label: "1.6 GHz" },
    { val: 1650000, label: "1.65 GHz", tags: ["unstable"], advanced: true },
    { val: 1700000, label: "1.7 GHz", tags: ["unstable", "experimental"], advanced: true },
  ],
  little: [
    { val: 2100000, label: "2.1 GHz" },
    { val: 2200000, label: "2.2 GHz" },
    { val: 2300000, label: "2.3 GHz" },
    { val: 2400000, label: "2.4 GHz" },
    { val: 2500000, label: "2.5 GHz", tag: "burst" },
    { val: 2600000, label: "2.6 GHz", tag: "burst" },
    { val: 2700000, label: "2.7 GHz", tags: ["burst", "expert"], advanced: true },
    { val: 2800000, label: "2.8 GHz", tags: ["burst", "expert", "max"], advanced: true },
  ],
  big: [
    { val: 2300000, label: "2.3 GHz" },
    { val: 2400000, label: "2.4 GHz" },
    { val: 2500000, label: "2.5 GHz" },
    { val: 2550000, label: "2.55 GHz", tags: ["burst", "expert", "max"], advanced: true },
  ],
};
