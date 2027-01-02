[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | **Türkçe** | [Tiếng Việt](README_vi.md)

# Modülün iç yapısı

KernelSU modülünün içeriği. Paketteki `overclock_mt6789.ko` yamasız gelir ve telefonda yamalanır. Kullanım için [ana README](../README_tr.md) dosyasına bakın.

## Yapı

| Yol | Görevi |
|---|---|
| `customize.sh` | Kurulumda cihaz kontrolü, `.ko` yaması ve ayar taşıma |
| `service.sh` | Açılışta her şeyi yükler |
| `uninstall.sh` | Stoka döner ve modül dosyalarını temizler |
| `scripts/apply_oc.sh` | GPU/CPU profilini uygular |
| `scripts/restore_oc.sh` | Stok saat hızlarını geri getirir |
| `system/bin/gpuvolt` | GPU voltajını hesaplar (`system/bin/src/gpuvolt` içindeki Rust kodundan Cargo ile derlenir) |
| `scripts/oc_lib.sh` | Ortak değişkenler ve yardımcılar |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Tanılama |
| `config/config.prop` | Saat hızı, voltaj ve açılış ayarları |
| `config/device_profile.prop` | İzinli modeller ve One UI sürümü |
| `config/extra_crcs.map` | Hiçbir cihaz modülünün içe aktarmadığı semboller için yedek CRC'ler |
| `system/bin/kopatch` | CRC'leri ve `vermagic` değerini yamalar |
| `system/bin/src/` | `kopatch` ve `gpuvolt` kaynak kodu, pakete girmez |
| `webroot/` | Derlenmiş WebUI |
| `state/` | Çalışma durumu ve günlükler |

## Kurulum

1. Modeli ve One UI ana sürümünü kontrol eder. `EXPECTED_MODELS` yoksa veya boşsa cihaz reddedilir.
2. `/system_dlkm/lib/modules`, `/vendor/lib/modules` ve `/vendor_dlkm/lib/modules` içinden sembol CRC'lerini toplar. `extra_crcs.map` yalnızca eksikleri tamamlar.
3. CRC'leri yamalar ve `vermagic` değerini `uname -r` ile eşleşecek şekilde yazar. CRC'si olmayan sembol varsa kurulum durur.
4. Eski derlemeleri ele alır: mümkünse kaldırır (değilse yeniden başlatma ister), yinelenen modül klasörlerini devre dışı bırakır ve artık kopyaları siler.
5. Eski `config.prop` içindeki tercihlerinizi (saat hızları, açılış anahtarları, voltaj ayarı) aktarır. Adımlar ve güvenlik sınırları her zaman yeni dosyadan gelir.

## Açılış

1. Cihazı yeniden kontrol eder, çekirdek değiştiyse tekrar yamalar.
2. Android ve `gpufreqv2` için bekler.
3. Modülü yükler. İki başarısız denemeden sonra vazgeçer.
4. Yalnızca `AUTO_APPLY=1` ise uygulayan `apply_oc.sh` betiğini çalıştırır.

`ADVANCED_PRESETS=0` iken açılışta Advanced bir saat hızı bulunursa daha güvenli bir değere inilir. Ayar dosyasına dokunulmaz. `gpu` veya `cpu` elle çalıştırılırsa bu geri düşüş atlanır.

## Uygulama nasıl çalışır

- GPU saat hızı 100 MHz adımlarla yükselir ve tam hedefe ulaşır.
- CPU saat hızı 50 MHz adımlarla yükselir ve tam hedefe ulaşır. Her adım saat hızını ve küçük küme voltajını birlikte yazar, ardından voltaj yazıcısını kapatır.
- GPU ve iki CPU kümesi için kesin üst sınırlar uygulanır.
- `applied_state` yüklü modüle bağlıdır, bu yüzden aynı değerler iki kez yazılmaz.

## Elle kullanım

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Uyumluluk

Yamalanmış bir CRC, çekirdek yapı düzenlerinin uyuştuğu anlamına gelmez. Farklı bir çekirdek derlemesi telefonu yine çökertebilir, kurtarma yönteminiz hazır olsun.
