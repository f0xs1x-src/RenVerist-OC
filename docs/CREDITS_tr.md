[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | **Türkçe** | [Tiếng Việt](CREDITS_vi.md)

# Emeği Geçenler

Bu, `overclock_mt6789` KernelSU modülünün GPL-2.0 altında paylaşılan Samsung MT6789 portudur (bkz. [`LICENSE`](../LICENSE)). Aşağıdaki herkese teşekkürler.

## Yazarlar

| Yazar | Katkı | Kaynak |
|---|---|---|
| **Anomali1304** ve katkıda bulunanlar | POCO M5 (`rock`, Linux 5.10) için özgün modül: GPU OPP tablosu ve `cpufreq-hw` LUT yaklaşımı, parametre tasarımı | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Modülün Linux 6.12 portu | [UltraLemon tabanlı](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | KernelSU zip paketleme, `kopatch`, Galaxy A15 üzerinde test | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Samsung G99 portu | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Samsung portu katkıları

- Çoklu model ve One UI 9 cihaz kontrolü
- Çekirdek CRC profili ve `extra_crcs.map`
- Modeller arası tek `.ko` için `vermagic` yeniden yazımı
- Varsayılan profil ve çipe özel voltaj hesabı
- WebUI düzeltmeleri, etiketler ve varsayılanlar

## Platform bileşenleri

- **Samsung:** Galaxy çekirdeği 6.12, vendor modülleri ve [GPLv2 kaynakları](https://opensource.samsung.com)
- **MediaTek:** MT6789 platform sürücüleri (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** modül çatısı ve WebUI barındırıcısı
- **Android / AOSP:** araç zinciri, derleme sistemi ve GKI manifesti

## Upstream lisans bildirimi

Upstream deposundaki bildirim şöyle:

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

Bu depo yalnızca yukarıdaki bildirimi değil, [`LICENSE`](../LICENSE) içinde GPL-2.0 metninin tamamını içerir.
