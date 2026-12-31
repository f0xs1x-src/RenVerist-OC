[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | **日本語** | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 技術メモ: Samsung MT6789

内部の仕組み。使い方は [README](README_ja.md).

## 1 つの `.ko` で複数機種

- ドライバはシンボル名で探します。
- `kopatch` が端末上で `vermagic` と CRC を書き換えます。不足分は `config/extra_crcs.map` か名前解決で補います。
- OPP、AVS、電力表、温度制御は異なる場合があります。`patch_em_table()` は最上位の周波数だけ変え、復元しません。

## 新しい端末の確認

`verify.sh` を実行し、`cpu_lut_table` が `OK` か確認、`gpu_signed_opp_table` を取得し、`AUTO_APPLY=0` で 1 段だけ手動適用して `dmesg` と温度を見ます。

## 電圧

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

0 行目は無視し、625 単位に切り上げます。little は LUT の 1 行目と 3 行目から算出。big は EEM/MCUPM 管理のため純正のままです。

## 制限

- big の電圧と USRAM/EEM テーブルは調整できません。
- 純正の温度制御でクロックが下がることがあります。
- `CPU_VOLT_WRITE_ENABLE=1` を常用しないこと。LUT が壊れ、完全な電源オフが必要になります。
- LUT の電圧フィールド（ビット 28:12）はソース上で未検証です。

## クラスタが目標未満で止まる

古い QoS 要求が原因のことがあります。モジュールは旧純正上限の要求だけを動かします（`CPU_GUARD_STALE_TOP=0` で無効、`CPU_GUARD_FORCE_MAX=1` は旧方式）。

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

値が正常でも下がる場合はファームウェア側の制限です。

## Temproot

完全な再起動で root は消えます。ソフトリブート（`/data/adb/ksud soft-reboot`）なら root と OC が残ります。
