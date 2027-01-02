[English](README.md) | [Bahasa Indonesia](README_ID.md) | **简体中文** | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# 模块内部说明

KernelSU 模块的内容。附带的 `overclock_mt6789.ko` 以未打补丁的形式发布，在手机上打补丁。使用方法请见[主 README](../README_zh_CN.md)。

## 目录结构

| 路径 | 作用 |
|---|---|
| `customize.sh` | 安装时检查设备、给 `.ko` 打补丁并迁移配置 |
| `service.sh` | 开机时加载全部内容 |
| `uninstall.sh` | 恢复原厂并清理模块文件 |
| `scripts/apply_oc.sh` | 应用 GPU/CPU 配置 |
| `scripts/restore_oc.sh` | 恢复原厂频率 |
| `system/bin/gpuvolt` | 计算 GPU 电压（用 Cargo 从 `system/bin/src/gpuvolt` 的 Rust 代码编译） |
| `scripts/oc_lib.sh` | 共享变量与辅助函数 |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | 诊断 |
| `config/config.prop` | 频率、电压与开机设置 |
| `config/device_profile.prop` | 允许的机型和 One UI 版本 |
| `config/extra_crcs.map` | 为设备模块均未导入的符号提供备用 CRC |
| `system/bin/kopatch` | 给 CRC 和 `vermagic` 打补丁 |
| `system/bin/src/` | `kopatch` 和 `gpuvolt` 的源码，不随包发布 |
| `webroot/` | 编译好的 WebUI |
| `state/` | 运行状态与日志 |

## 安装

1. 检查机型和 One UI 主版本号。如果 `EXPECTED_MODELS` 缺失或为空，则拒绝该设备。
2. 从 `/system_dlkm/lib/modules`、`/vendor/lib/modules` 和 `/vendor_dlkm/lib/modules` 收集符号 CRC。`extra_crcs.map` 只补缺。
3. 给 CRC 打补丁，并改写 `vermagic` 以匹配 `uname -r`。只要有符号缺少 CRC，安装即停止。
4. 处理旧版本：能卸载就卸载（否则要求重启），禁用重复的模块文件夹并删除残留副本。
5. 沿用旧 `config.prop` 中你自己的选择（频率、开机开关、电压微调）。步进和安全限制始终取自新文件。

## 开机

1. 再次检查设备，内核有变化则重新打补丁。
2. 等待 Android 和 `gpufreqv2`。
3. 加载模块，失败两次后停止尝试。
4. 运行 `apply_oc.sh`，仅当 `AUTO_APPLY=1` 时应用。

当 `ADVANCED_PRESETS=0` 时，开机应用若发现 Advanced 频率，会回退到更安全的频率。配置文件不会改动。手动运行 `gpu` 或 `cpu` 会跳过此回退。

## 应用原理

- GPU 频率以 100 MHz 为步进提升，并精确到达目标值。
- CPU 频率以 50 MHz 为步进提升，并精确到达目标值。每一步同时写入频率和小核簇电压，然后关闭电压写入器。
- GPU 和两个 CPU 簇都设有硬性上限。
- `applied_state` 与已加载的模块绑定，相同的值不会写入两次。

## 手动使用

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 兼容性

CRC 打了补丁不代表内核结构体布局一致。不同的内核版本仍可能让手机崩溃，请备好恢复手段。
