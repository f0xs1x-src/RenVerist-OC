[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | **日本語** | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | [Tiếng Việt](README_vi.md)

# モジュールの内部構成

KernelSU モジュールの中身です。同梱の `overclock_mt6789.ko` は未パッチで配布され、端末上でパッチされます。使い方は [メイン README](../README_ja.md) を参照してください。

## 構成

| パス | 役割 |
|---|---|
| `customize.sh` | インストール時の端末チェック、`.ko` のパッチ、設定の移行 |
| `service.sh` | 起動時にすべてを読み込む |
| `uninstall.sh` | 純正に戻し、モジュールファイルを片付ける |
| `scripts/apply_oc.sh` | GPU/CPU プロファイルを適用する |
| `scripts/restore_oc.sh` | 純正クロックに戻す |
| `system/bin/gpuvolt` | GPU 電圧を算出する（`system/bin/src/gpuvolt` の Rust から Cargo でビルド） |
| `scripts/oc_lib.sh` | 共有の変数と関数 |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | 診断 |
| `config/config.prop` | クロック、電圧、起動の設定 |
| `config/device_profile.prop` | 許可する機種と One UI バージョン |
| `config/extra_crcs.map` | 端末のどのモジュールもインポートしないシンボル用の予備 CRC |
| `system/bin/kopatch` | CRC と `vermagic` をパッチする |
| `system/bin/src/` | `kopatch` と `gpuvolt` のソース（配布に含まれない） |
| `webroot/` | ビルド済み WebUI |
| `state/` | 実行時の状態とログ |

## インストール

1. 機種と One UI のメジャーバージョンを確認します。`EXPECTED_MODELS` がないか空の場合、端末は拒否されます。
2. `/system_dlkm/lib/modules`、`/vendor/lib/modules`、`/vendor_dlkm/lib/modules` からシンボル CRC を収集します。`extra_crcs.map` は不足分のみを補います。
3. CRC をパッチし、`uname -r` に合わせて `vermagic` を書き換えます。CRC のないシンボルがあればインストールを中止します。
4. 古いビルドを処理します。可能ならアンロードし（不可なら再起動を求めます）、重複するモジュールフォルダーを無効化し、残ったコピーを削除します。
5. 古い `config.prop` からユーザーの設定（クロック、起動スイッチ、電圧トリム）を引き継ぎます。ステップと安全上限は常に新しいファイルのものを使います。

## 起動

1. 端末を再確認し、カーネルが変わっていれば再パッチします。
2. Android と `gpufreqv2` を待ちます。
3. モジュールを読み込みます。2 回失敗すると中止します。
4. `apply_oc.sh` を実行します。`AUTO_APPLY=1` の場合のみ適用します。

`ADVANCED_PRESETS=0` の場合、起動時の適用で Advanced クロックが見つかると、より安全な値に下げます。設定ファイルは変更しません。`gpu` や `cpu` を手動で実行するとこのフォールバックは行われません。

## 適用の仕組み

- GPU クロックは 100 MHz 刻みで上がり、目標値ちょうどに到達します。
- CPU クロックは 50 MHz 刻みで上がり、目標値ちょうどに到達します。各ステップでクロックと little クラスター電圧を同時に書き込み、その後電圧ライターをオフにします。
- GPU と両 CPU クラスターには固定の上限があります。
- `applied_state` は読み込まれたモジュールに紐づくため、同じ値を二重に書き込みません。

## 手動で使う

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## 互換性

CRC をパッチしても、カーネル構造体のレイアウトが一致するとは限りません。異なるカーネルビルドでは端末がクラッシュする可能性があるため、復旧手段を用意してください。
