[English](CREDITS.md) | [Bahasa Indonesia](CREDITS_ID.md) | [简体中文](CREDITS_zh_CN.md) | [繁體中文](CREDITS_zh_TW.md) | [日本語](CREDITS_ja.md) | [한국어](CREDITS_ko.md) | [Español](CREDITS_es.md) | [Português (BR)](CREDITS_pt_BR.md) | [Français](CREDITS_fr.md) | [Deutsch](CREDITS_de.md) | [Русский](CREDITS_ru.md) | [Türkçe](CREDITS_tr.md) | **Tiếng Việt**

# Ghi nhận đóng góp

Đây là bản port Samsung MT6789 của module KernelSU `overclock_mt6789`, chia sẻ theo GPL-2.0 (xem [`LICENSE`](../LICENSE)). Cảm ơn tất cả những người dưới đây.

## Tác giả

| Tác giả | Đóng góp | Nguồn |
|---|---|---|
| **Anomali1304** và những người đóng góp | Module gốc cho POCO M5 (`rock`, Linux 5.10): cách tiếp cận bảng OPP GPU và LUT `cpufreq-hw`, thiết kế tham số | [Overclock_MT6789](https://github.com/Anomali1304/Overclock_MT6789) (GPL-2.0) |
| **Lemon UI ROM** | Port module lên Linux 6.12 | [Dựa trên UltraLemon](https://github.com/Lemon-UI-Rom/UltraLemon-), [Telegram](https://t.me/lemonuiromupdates) |
| **mylove90** | Đóng gói zip KernelSU, `kopatch`, thử nghiệm trên Galaxy A15 | [UltraLemon](https://github.com/mylove90/UltraLemon), branch `v6.12` (GPL-2.0) |
| **f0xs1x-src** | Port cho Samsung G99 | [GitHub](https://github.com/f0xs1x-src/overclock-mt6789), [Telegram](https://t.me/f0xs1xsrc) |

### Đóng góp của bản port Samsung

- Kiểm tra thiết bị nhiều mẫu máy và One UI 9
- Hồ sơ CRC của kernel và `extra_crcs.map`
- Ghi lại `vermagic` để một `.ko` dùng được cho nhiều mẫu
- Hồ sơ mặc định và tính điện áp theo từng chip
- Sửa lỗi, nhãn và giá trị mặc định của WebUI

## Thành phần nền tảng

- **Samsung:** kernel Galaxy 6.12, module vendor và [mã nguồn GPLv2](https://opensource.samsung.com)
- **MediaTek:** driver nền tảng MT6789 (`gpufreq`, GED, `cpufreq-hw`, MFGPLL)
- **KernelSU:** framework module và máy chủ WebUI
- **Android / AOSP:** toolchain, hệ thống build và manifest GKI

## Thông báo giấy phép từ upstream

Đây là thông báo từ repo upstream:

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

Repo này kèm toàn văn GPL-2.0 trong [`LICENSE`](../LICENSE), không chỉ thông báo ở trên.
