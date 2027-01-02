[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | **日本語** | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | [Tiếng Việt](CREDITS_vi.md)

# クレジット

これは KernelSU モジュール `overclock_mt6789` の Samsung MT6789 移植版で、GPL-2.0 で公開しています（[`LICENSE`](../LICENSE) を参照）。以下の皆さんに感謝します。

## 作者

| 作者 | 貢献内容 | ソース |
|---|---|---|
| **Anomali1304** と貢献者 | POCO M5（`rock`、Linux 5.10）向けのオリジナルモジュール：GPU OPP テーブルと `cpufreq-hw` LUT の手法、パラメータ設計 | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | モジュールの Linux 6.12 への移植 | [UltraLemon ベース](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | KernelSU zip のパッケージ化、`kopatch`、Galaxy A15 でのテスト | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Samsung G99 への移植 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Samsung 移植版での貢献

- 複数機種と One UI 9 のデバイスチェック
- カーネル CRC プロファイルと `extra_crcs.map`
- 機種をまたぐ `.ko` のための `vermagic` 書き換え
- デフォルトプロファイルとチップごとの電圧算出
- WebUI の修正、ラベル、デフォルト値

## プラットフォームコンポーネント

- **Samsung:** Galaxy カーネル 6.12、ベンダーモジュール、[GPLv2 ソース](https://opensource.samsung.com)
- **MediaTek:** MT6789 プラットフォームドライバー（`gpufreq`、GED、`cpufreq-hw`、MFGPLL）
- **KernelSU:** モジュールフレームワークと WebUI ホスト
- **Android / AOSP:** ツールチェーン、ビルドシステム、GKI マニフェスト

## アップストリームのライセンス表示

以下はアップストリームリポジトリの表示です。

> This project builds and packages Linux kernel sources and out-of-tree kernel
> modules, which are themselves licensed GPL-2.0. The build scripts, stage
> definitions, and CI configuration in this repository are likewise distributed
> under the terms of the GNU General Public License, version 2, as published by
> the Free Software Foundation.
>
> The full license text is available at:
> <https://www.gnu.org/licenses/old-licenses/gpl-2.0.html>
>
> Individual components (the kernel source pulled by `stages/10-download.sh`,
> KernelSU / KernelSU-Next / ReSukiSU, SUSFS, vendor MediaTek modules) retain
> their own upstream licenses — see each project's own repository for details.

このリポジトリには上記の表示だけでなく、GPL-2.0 の全文を [`LICENSE`](../LICENSE) に収録しています。
