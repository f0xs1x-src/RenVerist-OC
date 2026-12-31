[English](README.md) | [Bahasa Indonesia](README_ID.md) | **简体中文** | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# 模块内部

自带的 `.ko` 是未打补丁的，安装时在手机上打补丁。用法见[主 README](../README_zh_CN.md)。

## 目录结构

| 路径 | 作用 |
|---|---|
| `customize.sh` | 检查设备、给 `.ko` 打补丁、迁移配置 |
| `service.sh` | 开机加载 |
| `uninstall.sh` | 恢复原厂并清理 |
| `scripts/apply_oc.sh`, `restore_oc.sh` | 应用或还原频率 |
| `scripts/gpu_auto_volt` | 计算 GPU 电压 |
| `scripts/oc_lib.sh` | 共享变量和函数 |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | 诊断 |
| `config/` | 设置、允许的设备、额外 CRC |
| `system/bin/kopatch` | 修补 CRC 和 `vermagic` |
| `webroot/`, `state/` | WebUI、状态和日志 |

## 安装与开机

1. 安装器检查机型和 One UI，从厂商模块和 `extra_crcs.map` 收集 CRC，然后打补丁。
2. 尽量卸载旧版本，禁用重复模块目录，迁移旧设置（安全上限不迁移）。
3. 开机时检查设备，内核变了就重新打补丁，加载模块（最多失败两次），`AUTO_APPLY=1` 时应用。

## 应用过程

GPU 按 100 MHz 递增。CPU 向下取整到 50 MHz，每步同时写频率和小核电压。频率有硬上限。

## 手动使用

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 兼容性

CRC 匹配不代表内核结构体布局一致。请准备好恢复手段。
