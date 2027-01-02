[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | **日本語** | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# 技術ノート：Samsung MT6789（One UI 9 / Linux 6.12）

この文書は内部の仕組みを説明します。使い方は [`README_ja.md`](README_ja.md) を参照してください。

## 1 つの `.ko` で複数機種に対応

同じ `overclock_mt6789.ko` が端末上で調整されるため、対応全機種をカバーします。

- ドライバー（`cpufreq-hw`、`gpufreq`、`fhctl`、GED）は固定アドレスではなくシンボル名で検索します。
- `kopatch` は端末の `uname -r` に合わせて `vermagic` を書き換えます。
- CRC は端末内のモジュールから取得します。不足分は `config/extra_crcs.map` が補います。
- それでも CRC が欠けている場合は、チェックを省略せずパッチ適用を失敗させます。
- モジュールには basic と extended の両方のバージョンテーブルがあるため、`kopatch` はインポートシンボルを 2 回ずつ報告します（67 シンボル、134 エントリ）。

端末ごとに異なり得るもの：DVFS/OPP テーブル、AVS、電力テーブル、サーマルポリシー。`patch_em_table()` は最上位ステートの周波数のみを変更し（`power`/`cost` は変更しない）、アンロード時に元へ戻しません。

`config/Module.symvers` はビルド時の modpost 専用です。その CRC はインストール時に置き換えられます。

## 新しい端末の確認

1. `scripts/verify.sh` を実行します。`state/load.log` に `re-patched OK` または `module: loaded` が表示されるはずです。
2. `cpu_lut_table` をダンプします。`sw_freq(RAM)` と `hw_freq(MMIO)` の両方が `OK` である必要があります。
3. `gpu_signed_opp_table` をダンプして、チップ固有の電圧を確認します。
4. `AUTO_APPLY=0` のまま、`dmesg` と温度を監視しながら手動で 1 段ずつ適用します。

パラメータは `/sys/module/overclock_mt6789/parameters/` にあります。

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- 行 0 は動作中の OC に上書きされるためスキップします。
- ステップはチップのカーブに従い、下限と上限があります。
- 結果は PMIC ステップに切り上げます（625 raw、1 raw = 10 uV）。
- ランタイムテーブルがない場合は、ベンダーのアンカーに対する純正スナップショットを使います。

## CPU

`apply_oc.sh` はクロックを段階的に上げます。各ステップで 1 回の LUT 更新によりクロックと little クラスター電圧を書き込み、その後ライターをオフにします。

- **Little：** 電圧は LUT の行 1 と 3 から取得します。
- **Big：** 純正電圧のままです。`vproc12` は EEM/MCUPM が管理するため、LUT の電圧フィールドは効果がありません。

## 既知の制限

- `/dev/mem` や EEM/phyvolt のインターフェースがないため、USRAM/EEM テーブルと big クラスター電圧は調整できません。
- 端末が熱くなると、純正のサーマルポリシーがクロックを下げることがあります。
- `CPU_VOLT_WRITE_ENABLE=1` を有効のままにしないでください。繰り返し書き込むと、完全に電源を切るまで LUT が壊れたままになることがあります。
- LUT の電圧フィールド（ビット 28:12）はソースで検証されていません。

## クラスターが目標より下で止まる

cpufreq は QoS リクエストから `policy->max` を再計算します。古い純正の上限に残ったリクエストがあると、クラスターが OC クロックの 1 段下に留まることがあります。

- モジュールは古い上限に残されたリクエストのみを移動します。ユーザー自身のロックやサーマル制限はそのままです。
- `CPU_GUARD_STALE_TOP=0` で無効にできます。
- `policy->max` を強制する旧動作は `CPU_GUARD_FORCE_MAX=1` です。

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

両方が正常に見えてもクラスターが下がる場合、制限はファームウェアにあります。報告には `cpu_limits` の出力と `dmesg | grep overclock_mt6789` を添えてください。

## Temproot

完全に再起動すると、temproot を再実行するまで root は失われます。ソフトリブート（`/data/adb/ksud soft-reboot`）なら root と動作中の OC は維持されます。
