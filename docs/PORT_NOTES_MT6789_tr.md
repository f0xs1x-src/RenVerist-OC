[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | **Türkçe** | [Tiếng Việt](PORT_NOTES_MT6789_vi.md)

# Mühendislik notları: Samsung MT6789 (One UI 9 / Linux 6.12)

Bu belge iç işleyişi anlatır. Kullanım için [`README_tr.md`](README_tr.md) dosyasına bakın.

## Birkaç model için tek `.ko`

Aynı `overclock_mt6789.ko` telefonda uyarlandığı için desteklenen tüm modelleri kapsar:

- Sürücüler (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) sabit adreslerle değil sembol adıyla bulunur.
- `kopatch`, `vermagic` değerini telefonun `uname -r` çıktısına göre yeniden yazar.
- CRC'ler telefondaki modüllerden alınır. Eksikleri `config/extra_crcs.map` tamamlar.
- Hâlâ eksik bir CRC varsa, kontrol atlanmaz; yama başarısız olur.
- Modülde hem temel hem genişletilmiş sürüm tablosu vardır, bu yüzden `kopatch` içe aktarılan her sembolü iki kez bildirir (67 sembol, 134 girdi).

Cihaza göre değişebilenler: DVFS/OPP tabloları, AVS, güç tablosu ve termal politika. `patch_em_table()` yalnızca en üst durumun frekansını değiştirir (`power`/`cost` değil) ve modül kaldırılırken geri yüklemez.

`config/Module.symvers` yalnızca derleme sırasındaki modpost içindir. CRC'leri kurulumda değiştirilir.

## Yeni bir cihazı kontrol etme

1. `scripts/verify.sh` çalıştırın. `state/load.log` içinde `re-patched OK` veya `module: loaded` görünmeli.
2. `cpu_lut_table` dökümünü alın: hem `sw_freq(RAM)` hem `hw_freq(MMIO)` `OK` olmalı.
3. Çipin kendi voltajlarını görmek için `gpu_signed_opp_table` dökümünü alın.
4. `AUTO_APPLY=0` iken `dmesg` ve sıcaklığı izleyerek tek bir adımı elle uygulayın.

Parametreler `/sys/module/overclock_mt6789/parameters/` altındadır.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- Etkin bir OC üzerine yazdığı için 0. satır atlanır.
- Adım, alt ve üst sınırla çipin eğrisini izler.
- Sonuç PMIC adımına yukarı yuvarlanır (625 raw, 1 raw = 10 uV).
- Çalışma zamanı tablosu yoksa, vendor referans noktalarına göre stok anlık görüntüye dönülür.

## CPU

`apply_oc.sh` saat hızlarını kademeli artırır. Her kademe, saat hızını ve küçük küme voltajını tek bir LUT güncellemesiyle yazar, ardından yazıcı kapatılır.

- **Little:** voltaj LUT'un 1. ve 3. satırlarından gelir.
- **Big:** stok voltajda kalır. `vproc12` EEM/MCUPM tarafından yönetildiği için LUT voltaj alanı burada etkisizdir.

## Bilinen sınırlar

- `/dev/mem` veya EEM/phyvolt arayüzü yok, bu yüzden USRAM/EEM tabloları ve büyük küme voltajı ayarlanamaz.
- Telefon ısındığında stok termal politika saat hızlarını yine düşürebilir.
- `CPU_VOLT_WRITE_ENABLE=1` açık bırakmayın. Tekrarlanan yazmalar, cihazı tamamen kapatana kadar LUT'u bozabilir.
- LUT voltaj alanı (28:12 bitleri) kaynak kodda doğrulanmadı.

## Küme hedefin altında takılıyor

cpufreq, `policy->max` değerini QoS isteklerinden yeniden hesaplar. Eski stok üst sınırda kalan bir istek, kümeyi OC hızının bir adım altında tutabilir.

- Modül yalnızca eski sınırda kalan istekleri taşır. Kendi kilitleriniz ve termal sınırlar olduğu gibi kalır.
- `CPU_GUARD_STALE_TOP=0` ile kapatılır.
- `policy->max` değerini zorlayan eski davranış `CPU_GUARD_FORCE_MAX=1` ile açılır.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

İkisi de normal görünüp küme yine düşüyorsa sınır firmware'dedir. Raporunuza `cpu_limits` çıktısını ve `dmesg | grep overclock_mt6789` sonucunu ekleyin.

## Temproot

Tam yeniden başlatma, temproot'u tekrar çalıştırana kadar root'u kaldırır. Soft reboot (`/data/adb/ksud soft-reboot`) root'u ve etkin OC'yi korur.
