import { useStore } from "../hooks/useStore";
import { runShell } from "../services/bridge";
import { createStore } from "../utils/createStore";
import { lsGet, lsSet } from "../utils/storage";
import en from "./locales/en.json";
import id from "./locales/id.json";
import zh_CN from "./locales/zh_CN.json";
import zh_TW from "./locales/zh_TW.json";
import ja from "./locales/ja.json";
import ko from "./locales/ko.json";
import es from "./locales/es.json";
import pt_BR from "./locales/pt_BR.json";
import fr from "./locales/fr.json";
import de from "./locales/de.json";
import ru from "./locales/ru.json";
import tr from "./locales/tr.json";
import vi from "./locales/vi.json";

export type LangCode =
  | "en"
  | "id"
  | "zh_CN"
  | "zh_TW"
  | "ja"
  | "ko"
  | "es"
  | "pt_BR"
  | "fr"
  | "de"
  | "ru"
  | "tr"
  | "vi";

export type TranslationKey = keyof typeof en;

export interface LanguageOption {
  code: LangCode;
  nativeName: string;
}

export const LANGUAGES: LanguageOption[] = [
  { code: "en", nativeName: "English" },
  { code: "id", nativeName: "Bahasa Indonesia" },
  { code: "zh_CN", nativeName: "简体中文" },
  { code: "zh_TW", nativeName: "繁體中文" },
  { code: "ja", nativeName: "日本語" },
  { code: "ko", nativeName: "한국어" },
  { code: "es", nativeName: "Español" },
  { code: "pt_BR", nativeName: "Português (BR)" },
  { code: "fr", nativeName: "Français" },
  { code: "de", nativeName: "Deutsch" },
  { code: "ru", nativeName: "Русский" },
  { code: "tr", nativeName: "Türkçe" },
  { code: "vi", nativeName: "Tiếng Việt" },
];

const LOCALES: Record<LangCode, Record<TranslationKey, string>> = {
  en,
  id,
  zh_CN,
  zh_TW,
  ja,
  ko,
  es,
  pt_BR,
  fr,
  de,
  ru,
  tr,
  vi,
};

export const LANGUAGE_KEY = "oc_lang";
const LANGUAGE_REV_KEY = "oc_lang_rev";
const LANGUAGE_REV = "2";
export const languageStore = createStore<{ lang: LangCode }>({ lang: "en" });

function isLangCode(value: string | null): value is LangCode {
  return Boolean(value) && Object.prototype.hasOwnProperty.call(LOCALES, value);
}

function matchLang(locale: string): LangCode {
  const tags = locale.toLowerCase().replace(/_/g, "-").split("-");
  const base = tags[0] === "in" ? "id" : tags[0];
  if (base === "zh") {
    if (tags.includes("hans")) return "zh_CN";
    return tags.some((tag) => ["hant", "tw", "hk", "mo"].includes(tag)) ? "zh_TW" : "zh_CN";
  }
  if (base === "pt") return "pt_BR";
  return isLangCode(base) ? base : "en";
}

const LOCALE_CMD = [
  "v=$(settings get system system_locales 2>/dev/null)",
  'v=${v%%,*}; [ "$v" = null ] && v=',
  "v=${v:-$(getprop persist.sys.locale)}",
  'echo "${v:-$(getprop ro.product.locale)}"',
].join("; ");

async function systemLocale(): Promise<string> {
  const result = await runShell(LOCALE_CMD, 4000);
  return result.e === 0 ? result.o.trim() : "";
}

function saveLanguage(lang: LangCode): void {
  lsSet(LANGUAGE_KEY, lang);
  lsSet(LANGUAGE_REV_KEY, LANGUAGE_REV);
}

function showLanguage(lang: LangCode): void {
  languageStore.set({ lang });
  document.documentElement.lang = lang.replace("_", "-");
}

export async function initLanguage(): Promise<void> {
  const saved = lsGet(LANGUAGE_KEY);
  const stale = saved === "en" && lsGet(LANGUAGE_REV_KEY) !== LANGUAGE_REV;
  if (isLangCode(saved) && !stale) {
    showLanguage(saved);
    return;
  }
  const system = await systemLocale();
  const lang = matchLang(system || navigator.language || "en");
  showLanguage(lang);
  if (system) saveLanguage(lang);
}

export function setLanguage(lang: LangCode): void {
  if (!isLangCode(lang)) return;
  showLanguage(lang);
  saveLanguage(lang);
}

export function t(key: TranslationKey, vars?: Record<string, string | number>): string {
  const dict = LOCALES[languageStore.get().lang] || en;
  let text = dict[key] ?? en[key] ?? key;
  if (vars) {
    for (const [name, value] of Object.entries(vars)) {
      text = text.split("{" + name + "}").join(String(value));
    }
  }
  return text;
}

export function useI18n(): typeof t {
  useStore(languageStore);
  return t;
}

export function docsUrl(lang: LangCode = languageStore.get().lang): string {
  const code = lang === "id" ? "ID" : lang;
  const file = lang === "en" ? "README.md" : `README_${code}.md`;
  return `https://github.com/f0xs1x-src/RenVerist-OC/blob/main/docs/${file}`;
}
