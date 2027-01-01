import { ACCENTS, LINKS } from "../config/constants";
import { useStore } from "../hooks/useStore";
import { docsUrl, LANGUAGES, languageStore, t, useI18n, type TranslationKey } from "../i18n";
import { openExternal } from "../services/external";
import { advancedStore, setAdvancedPresets } from "../store/advanced";
import { clampToBasicPresets, deviceStore } from "../store/device";
import { openModal } from "../store/modal";
import { openPicker } from "../store/picker";
import { applyAccent, applyTheme, themeStore } from "../store/theme";
import { showToast } from "../store/toast";

export function SettingsTab() {
  useI18n();
  const device = useStore(deviceStore);
  const advanced = useStore(advancedStore);
  const { theme, accent } = useStore(themeStore);
  const { lang } = useStore(languageStore);
  const langName = LANGUAGES.find((item) => item.code === lang)?.nativeName || "English";

  const toggleAdvancedPresets = () => {
    if (advanced.enabled) {
      setAdvancedPresets(false);
      void clampToBasicPresets();
      return;
    }
    openModal(t("modal.advancedTitle"), t("modal.advancedBody"), {
      countdown: 10,
      confirm: {
        label: t("modal.ok"),
        onClick: () => setAdvancedPresets(true),
      },
      cancelLabel: t("modal.cancel"),
    });
  };

  const openLink = async (url: string) => {
    const ok = await openExternal(url);
    if (!ok) showToast(t("toast.linkFailed"), "warn");
  };

  const openDocs = () => {
    void openLink(docsUrl());
  };

  const openAbout = () => {
    const infoVer = device.ready ? "v" + device.version : "-";
    openModal(
      t("modal.aboutTitle"),
      t("modal.aboutBody", { version: infoVer }),
      {
        confirm: {
          label: t("modal.openGithub"),
          onClick: () => {
            void openLink(LINKS.repo);
          },
        },
        cancelLabel: t("modal.close"),
      }
    );
  };

  const openCoffee = () => {
    openModal(t("modal.supportTitle"), t("modal.supportBody"), {
      cancelLabel: t("modal.close"),
    });
  };

  const openLanguage = () => openPicker("language");

  return (
    <>
      <div class="card">
        <div class="chead"><h2>{t("settings.theme")}</h2></div>
        <div class="theme-cards" id="themeGroup" role="radiogroup" aria-label={t("settings.theme")}>
          {(["light", "system", "dark"] as const).map((item) => {
            const active = theme === item;
            const key: TranslationKey =
              item === "system" ? "theme.auto" : item === "light" ? "theme.light" : "theme.dark";
            return (
              <button
                type="button"
                role="radio"
                class={"theme-card" + (active ? " active" : "")}
                data-mode={item}
                aria-checked={active ? "true" : "false"}
                onClick={() => {
                  if (theme === item) return;
                  applyTheme(item);
                }}
              >
                <span class="theme-thumb" aria-hidden="true"><i></i><i></i><i></i></span>
                <span>{t(key)}</span>
                <span class="theme-radio" aria-hidden="true"></span>
              </button>
            );
          })}
        </div>
      </div>

      <div class="card">
        <div class="chead"><h2>{t("settings.accentColor")}</h2></div>
        <div class="swatches" id="accentGroup">
          {ACCENTS.map((item) => {
            const active = accent === item.id;
            return (
              <button
                type="button"
                class={"swatch" + (active ? " active" : "")}
                data-accent={item.id}
                style={{ background: item.color }}
                aria-label={t(`accent.${item.id}` as TranslationKey)}
                aria-pressed={active ? "true" : "false"}
                onClick={() => {
                  if (accent === item.id) return;
                  applyAccent(item.id);
                }}
              >
                <svg viewBox="0 0 24 24">
                  <path
                    fill="none"
                    stroke="currentColor"
                    stroke-width="3.2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    d="M5.5 12.5l4.2 4.2 8.8-9.2"
                  />
                </svg>
              </button>
            );
          })}
        </div>
      </div>

      <div class="card advanced-card">
        <div class="switch-row advanced-switch">
          <div class="advanced-copy">
            <span class="advanced-title">{t("settings.advancedTitle")}</span>
            <small>{t("settings.advancedSub")}</small>
          </div>
          <button
            type="button"
            class="tg"
            id="advancedPresets"
            role="switch"
            aria-checked={advanced.enabled ? "true" : "false"}
            onClick={toggleAdvancedPresets}
          ></button>
        </div>
      </div>

      <div class="card">
        <div class="chead"><h2>{t("settings.more")}</h2></div>
        <div class="menu-list">
          <button type="button" class="menu-item" id="btnLanguage" onClick={openLanguage}>
            <div class="menu-icon">
              <svg width="20" height="20" viewBox="0 0 24 24">
                <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-1 17.93c-3.95-.49-7-3.85-7-7.93 0-.62.08-1.21.21-1.79L9 15v1c0 1.1.9 2 2 2v1.93zm6.9-2.54c-.26-.81-1-1.39-1.9-1.39h-1v-3c0-.55-.45-1-1-1H8v-2h2c.55 0 1-.45 1-1V7h2c1.1 0 2-.9 2-2v-.41c2.93 1.19 5 4.06 5 7.41 0 2.08-.8 3.97-2.1 5.39z" />
              </svg>
            </div>
            <div class="menu-text">
              <b>{t("settings.languageTitle")}</b>
              <span>{langName}</span>
            </div>
          </button>

          <button type="button" class="menu-item" id="btnDocs" onClick={openDocs}>
            <div class="menu-icon">
              <svg width="20" height="20" viewBox="0 0 24 24">
                <path d="M14 2H6c-1.1 0-2 .9-2 2v16c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V8l-6-6zm2 16H8v-2h8v2zm0-4H8v-2h8v2zm-3-5V3.5L18.5 9H13z" />
              </svg>
            </div>
            <div class="menu-text">
              <b>{t("settings.docsTitle")}</b>
              <span>{t("settings.docsSub")}</span>
            </div>
          </button>

          <button type="button" class="menu-item" id="btnAbout" onClick={openAbout}>
            <div class="menu-icon">
              <svg width="20" height="20" viewBox="0 0 24 24">
                <path d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-6h2v6zm0-8h-2V7h2v2z" />
              </svg>
            </div>
            <div class="menu-text">
              <b>{t("settings.moduleInfoTitle")}</b>
              <span>{t("settings.moduleInfoSub")}</span>
            </div>
          </button>

          <button type="button" class="menu-item coffee" id="btnCoffee" onClick={openCoffee}>
            <div class="menu-icon">
              <svg width="20" height="20" viewBox="0 0 24 24">
                <path d="M20 3H4v10c0 2.21 1.79 4 4 4h6c2.21 0 4-1.79 4-4v-3h2c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2zm0 5h-2V5h2v3zM4 19h16v2H4z" />
              </svg>
            </div>
            <div class="menu-text">
              <b>{t("settings.coffeeTitle")}</b>
              <span>{t("settings.coffeeSub")}</span>
            </div>
          </button>
        </div>
      </div>
    </>
  );
}
