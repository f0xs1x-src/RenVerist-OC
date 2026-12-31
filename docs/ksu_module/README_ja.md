[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | **日本語** | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# モジュール内部

同梱の `.ko` は未パッチで、端末上でパッチします。使い方は [README](../README_ja.md).

## 構成

| パス | 内容 |
|---|---|
| `customize.sh` | 端末確認、パッチ、設定移行 |
| `service.sh` | 起動時ロード |
| `uninstall.sh` | 純正に戻して削除 |
| `scripts/apply_oc.sh`, `restore_oc.sh` | クロックの適用と復元 |
| `scripts/gpu_auto_volt` | GPU 電圧の計算 |
| `scripts/oc_lib.sh` | 共通の変数と関数 |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | 診断 |
| `config/` | 設定、許可端末、追加 CRC |
| `system/bin/kopatch` | CRC と `vermagic` のパッチ |
| `webroot/`, `state/` | WebUI、状態、ログ |

## インストールと起動

1. 機種と One UI を確認し、ベンダーモジュールと `extra_crcs.map` から CRC を集めてパッチ。
2. 可能なら旧版をアンロードし、重複フォルダを無効化、設定を移行（安全上限は除く）。
3. 起動時に確認、カーネルが変われば再パッチ、ロード（失敗は 2 回まで）、`AUTO_APPLY=1` なら適用。

## 適用の流れ

GPU は 100 MHz ずつ上げます。CPU は 50 MHz 単位に切り下げ、各ステップでクロックと little 電圧を同時に書き込みます。上限は固定です。

## 手動操作

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 互換性

CRC が合っても構造体レイアウトが同じとは限りません。復旧手段を用意してください。
