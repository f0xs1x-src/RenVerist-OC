[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | **Türkçe** | [Tiếng Việt](README_vi.md)

![RenVerist](../ksu_module/banner.png)

# RenVerist

MediaTek MT6789 (Helio G99), One UI 9 ve Linux 6.12 kullanan Samsung telefonlarda GPU ve CPU hız aşırtma. Bir KernelSU modülü; frekansları WebUI'den değiştirirsin.

> [!WARNING]
> Modül, çekirdek yapılarına ve donanım yazmaçlarına doğrudan yazan kodu zorla yükler. Donma, yeniden başlama, veri kaybı, aşırı ısınma veya bootloop olabilir. Risk sana ait.

## Desteklenen cihazlar

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC ve sürücüler aynı, ama DVFS tabloları, voltaj payı ve ısı davranışı farklı olabilir; aynı modelin iki cihazı bile.

## Kurulum

1. `renverist-oc.zip` dosyasını release veya CI'dan indir.
2. KernelSU Manager'da **Modüller > Depolamadan kur** ile zip'i seç.
3. Yeniden başlat (temproot'ta soft reboot yeterli).
4. Modülün WebUI'sini KernelSU Manager'dan aç.

Kurucu modeli ve One UI sürümünü kontrol eder, `.ko` dosyasını çekirdeğine göre yamalar. Çekirdek değişirse açılışta tekrar yamalar.

## Sadece temproot

Temproot modunda güncelleme ve kaldırma normal root'tan farklı yapılır:

### Güncelleme

1. `renverist-oc-latest.zip` dosyasını release veya CI'dan indir.
2. KernelSU Manager'da **Modüller > Depolamadan kur** ile yeni zip'i seç.
3. Soft reboot yap, bitince **tam yeniden başlat**.
4. Temproot'u tekrar çalıştır, sonra soft reboot yap.

### Kaldırma

1. KernelSU Manager'da **Modüller > `RenVerist`** bölümünde kapat ve kaldır.
2. Soft reboot yap, bitince **tam yeniden başlat**.
3. Temproot'u tekrar çalıştır, sonra soft reboot yap.

Neden bu adımlar? Android açıkken çekirdek modülü (`.ko`) değiştirilemez veya kaldırılamaz, bu yüzden yeniden başlatma gerekir.

## Kullanım

| Kontrol | Ne yapar |
|---|---|
| GPU | Preset seç veya frekans yaz, **Apply GPU**'ya bas |
| CPU | Little ve big preset seç, **Apply CPU**'ya bas |
| Apply on boot | Profili her açılışta uygular |
| Restore stock | Sonraki apply veya açılışa kadar stoka döner |
| Advanced presets | Daha yüksek frekansları açar |

Frekans ancak başarıyla uygulanırsa kaydedilir.

> [!CAUTION]
> Uzun ve ağır yükte GPU ile CPU'yu birlikte yükseltme. Telefon aniden kapanıp açılabilir, WebUI bunu engellemez.

## Yapılandırma

Ayarlar `config/config.prop` içinde (genelde `/data/adb/modules/renverist-oc/`).

| Anahtar | Ne yapar |
|---|---|
| `AUTO_APPLY` | Açılışta uygulamanın ana anahtarı |
| `AUTO_GPU`, `AUTO_CPU` | Açılışta neyin uygulanacağı |
| `ADVANCED_PRESETS` | Açılışta Advanced frekanslara izin |
| `GPU_TARGET_KHZ` | GPU frekansı |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | CPU frekansları |
| `GPU_VOLT_OFFSET_RAW` | GPU voltaj ayarı |
| `CPU_VOLT_OFFSET_RAW` | Little voltaj ayarı |
| `GPU_FAULT_GUARD` | Mali hatası olursa stoka döner |

İzinli modeller ve One UI kontrolü `config/device_profile.prop` içinde.

## Voltaj

Ham birim 10 uV (`80625` = 806.25 mV).

GPU ve little çipinin tablolarından hesaplanır, big stokta kalır.

GPU undervolt için `GPU_VOLT_OFFSET_RAW` değerini 625'er düşür, 10-15 dakika test et ve `dmesg`'de Mali hatası ara. Hata çıkarsa iki adım geri dön. Testte `AUTO_APPLY=0`. Günlük kullanımda düşük preset seç.

## Tanılama ve kurtarma

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Sorun teşhisi için yöneticide modülün **Action** düğmesine basın. Her kontrol PASS, WARN veya FAIL olarak işaretlenir ve rapor `Download/RenVerist/` klasörüne kaydedilir. Hata bildirirken ekleyin.

- Başarılı apply `gpu_oc_result` ve `cpu_oc_result` içinde `OK:` gösterir.
- Açılış apply'ından sonra telefon 180 saniye dayanamazsa `AUTO_APPLY` `0` olur.
- İki başarısız yüklemeden sonra denemeyi bırakır. Sorunu çöz, `state/boot_attempts` dosyasını sil.
- `.ko` kaldırılamazsa modülü kapatıp yeniden başlat.

## Derleme

`kernel_release` alanına `uname -r` yazıp **Build** workflow'unu çalıştır veya hazır çekirdek ağacıyla (`CONFIG_KALLSYMS_ALL=y`) derle:

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Yeni çekirdek sembollerini `config/Module.symvers` dosyasına ekle.

## Diğer belgeler

- [Modülün içi](ksu_module/README_tr.md)
- [Teknik notlar](PORT_NOTES_MT6789_tr.md)
- [Emeği geçenler](CREDITS_tr.md)

## Hata bildirimi

Issue aç veya [@f0xs1xsrc](https://t.me/f0xs1xsrc) ile iletişime geç: model, One UI sürümü, `uname -r`, modül sürümü, `verify.sh` çıktısı, `load.log` son 80 satır, `cpu_lut_table` ve tekrar adımları.

## Lisans

GPL-2.0, bkz. [`LICENSE`](../LICENSE). Çekirdek kaynakları [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F) adresinde.
