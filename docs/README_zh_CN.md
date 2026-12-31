[English](README.md) | [Bahasa Indonesia](README_ID.md) | **简体中文** | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# RenVerist

给搭载联发科 MT6789（Helio G99）、运行 One UI 9 / Linux 6.12 的三星手机超频 GPU 和 CPU。它是一个 KernelSU 模块，可以直接在 WebUI 里改频率。

> [!WARNING]
> 本模块会强制加载直接写内核结构和硬件寄存器的代码。可能死机、重启、丢数据、过热甚至卡开机。风险自负。

## 支持的设备

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

它们的 SoC 和厂商驱动相同，但 DVFS 表、电压余量和温控可能不同，同型号的两台机器也可能有差别。

## 安装

1. 从 release 或 CI 下载 `renverist-oc.zip`。
2. 在 KernelSU 管理器中进入 **模块 > 从存储安装**，选择该 zip。
3. 重启（如果用 temproot，软重启即可）。
4. 打开模块的 WebUI。

安装器会检查机型和 One UI 版本，并给 `.ko` 打补丁以匹配你的内核。内核变化后，开机时会重新打补丁。

## temproot 专用

在 temproot 模式下，更新和卸载的方法与普通 root 不同：

### 更新

1. 从 release 或 CI 下载 `renverist-oc-latest.zip`。
2. 在 KernelSU 管理器中进入 **模块 > 从存储安装**，选择要更新的 zip。
3. 先软重启，完成后再**完全重启**。
4. 重新获取 temproot，然后软重启。

### 卸载

1. 在 KernelSU 管理器中进入 **模块 > `RenVerist`**，停用后点卸载。
2. 先软重启，完成后再**完全重启**。
3. 重新获取 temproot，然后软重启。

为什么要这样做？因为 Android 运行期间无法替换或卸下内核模块（`.ko`），所以更新或卸载必须重启。

## 使用

| 控件 | 作用 |
|---|---|
| GPU | 选预设或填自定义频率，点 **Apply GPU** |
| CPU | 选小核和大核预设，点 **Apply CPU** |
| Apply on boot | 每次开机应用已保存的配置 |
| Restore stock | 恢复原厂频率，直到下次应用或开机 |
| Advanced presets | 解锁更高频率 |

应用成功后频率才会保存。

> [!CAUTION]
> 不要在长时间重负载下同时拉高 GPU 和 CPU。手机可能硬重置，WebUI 不会阻止你这样选。

## 配置

设置在 `config/config.prop`（通常位于 `/data/adb/modules/renverist-oc/`）。

| 键 | 作用 |
|---|---|
| `AUTO_APPLY` | 开机应用总开关 |
| `AUTO_GPU`, `AUTO_CPU` | 开机应用哪一部分 |
| `ADVANCED_PRESETS` | 开机时允许高级频率 |
| `GPU_TARGET_KHZ` | GPU 频率 |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU 频率，按 50 MHz 取整 |
| `GPU_VOLT_OFFSET_RAW` | GPU 电压微调 |
| `CPU_VOLT_OFFSET_RAW` | 小核电压微调 |
| `GPU_FAULT_GUARD` | 出现 Mali 错误就恢复原厂 |

允许的机型和 One UI 检查在 `config/device_profile.prop` 中设置。

## 电压

原始单位为 10 uV（`80625` = 806.25 mV）。GPU 和小核电压根据你芯片自身的表计算，大核保持原厂。

想给 GPU 降压？每次把 `GPU_VOLT_OFFSET_RAW` 降 625，压力测试 10-15 分钟并查看 `dmesg`。出现错误就回退两档。测试时保持 `AUTO_APPLY=0`。日常建议用低预设。

## 诊断与恢复

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
su -c "sh $M/scripts/selftest.sh"            # read-only checks
su -c "sh $M/scripts/selftest.sh apply"      # apply, record, restore
su -c "sh $M/scripts/selftest.sh watch 60"   # record while something is running
```

- 应用成功时 `gpu_oc_result` 和 `cpu_oc_result` 显示 `OK:`。
- 开机应用后如果手机撑不过 180 秒，`AUTO_APPLY` 会设为 `0`。
- 加载失败两次后模块停止尝试。修好问题后删除 `state/boot_attempts`。
- 如果 `.ko` 无法卸载，禁用模块并重启。

## 编译

运行 GitHub 的 **Build** 工作流，在 `kernel_release` 填入 `uname -r`；或用准备好的内核源码树（`CONFIG_KALLSYMS_ALL=y`）自行编译：

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

用到新的内核符号时，要加到 `config/Module.symvers`。

## 更多文档

- [模块内部](ksu_module/README_zh_CN.md)
- [技术笔记](PORT_NOTES_MT6789_zh_CN.md)
- [致谢](CREDITS_zh_CN.md)

## 反馈问题

提交 GitHub issue 或联系 [@f0xs1xsrc](https://t.me/f0xs1xsrc)。请附上机型、One UI 版本、`uname -r`、模块版本、`verify.sh` 输出、`load.log` 最后 80 行、`cpu_lut_table` 和复现步骤。

## 许可

GPL-2.0，见 [`LICENSE`](../LICENSE)。三星内核源码在 [Samsung Open Source](https://opensource.samsung.com)。
