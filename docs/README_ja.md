[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | **日本語** | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

MediaTek MT6789（Helio G99）、One UI 9、Linux 6.12 の Samsung 端末で GPU と CPU をオーバークロックする KernelSU モジュールです。クロックは WebUI から変えられます。

> [!WARNING]
> カーネル構造体とハードウェアレジスタに直接書き込むコードを強制ロードします。フリーズ、再起動、データ消失、発熱、ブートループの可能性があります。自己責任で。

## 対応端末

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC とドライバは同じでも、DVFS テーブル、電圧マージン、温度制御は違うことがあります。同じ機種でも個体差があります。

## インストール

1. release か CI から `renverist-oc.zip` を入手。
2. KernelSU Manager の **モジュール > ストレージからインストール** で zip を選択。
3. 再起動（temproot の場合はソフトリブートでも可）。
4. KernelSU Manager からモジュールの WebUI を開く。

インストーラーは機種と One UI を確認し、`.ko` をカーネルに合わせてパッチします。カーネルが変わると起動時に再パッチします。

## temproot の場合

temproot では、更新とアンインストールの手順が通常の root と異なります：

### 更新

1. release か CI から `renverist-oc-latest.zip` を入手。
2. KernelSU Manager の **モジュール > ストレージからインストール** で新しい zip を選択。
3. ソフトリブートし、終わったら**完全に再起動**。
4. もう一度 temproot を取得してソフトリブート。

### アンインストール

1. KernelSU Manager の **モジュール > `RenVerist`** で無効化してからアンインストール。
2. ソフトリブートし、終わったら**完全に再起動**。
3. もう一度 temproot を取得してソフトリブート。

なぜこの手順が必要かというと、Android の動作中はカーネルモジュール（`.ko`）を差し替えたり外したりできないため、更新や削除には再起動が必要だからです。

## 使い方

| 操作 | 内容 |
|---|---|
| GPU | プリセットか任意のクロックを選び **Apply GPU** |
| CPU | little と big のプリセットを選び **Apply CPU** |
| Apply on boot | 起動のたびに保存済み設定を適用 |
| Restore stock | 次の適用か起動まで純正に戻す |
| Advanced presets | より高いクロックを解放 |

適用に成功した時だけ保存されます。

> [!CAUTION]
> 重い負荷を長時間かけながら GPU と CPU を両方高くしないでください。強制再起動することがあり、WebUI は止めません。

## 設定

設定は `config/config.prop` にあります（通常 `/data/adb/modules/renverist-oc/`）。

| キー | 内容 |
|---|---|
| `AUTO_APPLY` | 起動時適用のメインスイッチ |
| `AUTO_GPU`, `AUTO_CPU` | 起動時に適用する側 |
| `ADVANCED_PRESETS` | 起動時に Advanced クロックを許可 |
| `GPU_TARGET_KHZ` | GPU クロック |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU クロック |
| `GPU_VOLT_OFFSET_RAW` | GPU 電圧の微調整 |
| `CPU_VOLT_OFFSET_RAW` | little 電圧の微調整 |
| `GPU_FAULT_GUARD` | Mali エラーが出たら純正に戻す |

許可機種と One UI チェックは `config/device_profile.prop` で設定します。

## 電圧

raw 単位は 10 uV（`80625` = 806.25 mV）。

GPU と little はチップ自身のテーブルから計算し、big は純正のままです。

低電圧化するには `GPU_VOLT_OFFSET_RAW` を 625 ずつ下げ、10〜15 分負荷テストして `dmesg` に Mali のエラーがないか確認します。エラーが出たら 2 段戻してください。テスト中は `AUTO_APPLY=0`。普段使いは低いプリセットがおすすめです。

## 診断と復旧

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

不具合の診断は、マネージャーでモジュールの **Action** を押してください。各項目が PASS / WARN / FAIL で表示され、レポートは `Download/RenVerist/` に保存されます。バグ報告に添付してください。

- 成功すると `gpu_oc_result` と `cpu_oc_result` に `OK:` が出ます。
- 起動時適用後 180 秒もたないと `AUTO_APPLY` が `0` になります。
- 2 回ロードに失敗すると停止します。直してから `state/boot_attempts` を削除。
- `.ko` がアンロードできなければ、モジュールを無効化して再起動。

## ビルド

GitHub の **Build** ワークフローで `kernel_release` に `uname -r` を入力するか、準備済みカーネルツリー（`CONFIG_KALLSYMS_ALL=y`）でビルドします：

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

新しいカーネルシンボルは `config/Module.symvers` に追加してください。

## その他の文書

- [モジュール内部](ksu_module/README_ja.md)
- [技術メモ](PORT_NOTES_MT6789_ja.md)
- [クレジット](CREDITS_ja.md)

## 不具合報告

GitHub issue か [@f0xs1xsrc](https://t.me/f0xs1xsrc) へ。機種、One UI ビルド、`uname -r`、モジュール版、`verify.sh` の出力、`load.log` の末尾 80 行、`cpu_lut_table`、再現手順を添えてください。

## ライセンス

GPL-2.0。[`LICENSE`](../LICENSE) を参照。Samsung のカーネルソースは [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F)。
