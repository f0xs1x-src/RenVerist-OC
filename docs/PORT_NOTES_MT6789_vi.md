[English](../PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | **Tiếng Việt**

# Ghi chú kỹ thuật: Samsung MT6789

Cách hoạt động bên trong. Cách dùng xem [README](README_vi.md).

## Một `.ko` cho nhiều mẫu

- Driver được tìm theo tên symbol.
- `kopatch` ghi lại `vermagic` và CRC trên máy; phần thiếu lấy từ `config/extra_crcs.map` hoặc phân giải theo tên.
- OPP, AVS, bảng công suất và nhiệt có thể khác. `patch_em_table()` chỉ đổi tần số cao nhất và không khôi phục.

## Kiểm tra máy mới

Chạy `verify.sh`, xác nhận `cpu_lut_table` là `OK`, dump `gpu_signed_opp_table`, rồi apply một bước với `AUTO_APPLY=0` và theo dõi `dmesg`, nhiệt độ.

## Điện áp

GPU:

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

Bỏ qua hàng 0, làm tròn lên bội 625. Little lấy từ hàng 1 và 3 của LUT; big giữ stock vì do EEM/MCUPM quản lý.

## Giới hạn

- Không chỉnh được điện áp big và bảng USRAM/EEM.
- Chính sách nhiệt stock vẫn có thể hạ xung.
- Đừng để `CPU_VOLT_WRITE_ENABLE=1` lâu dài: LUT có thể hỏng đến khi tắt nguồn hẳn.
- Trường điện áp LUT (bit 28:12) chưa được xác minh trong mã nguồn.

## Cụm kẹt dưới mục tiêu

Yêu cầu QoS cũ có thể giới hạn cụm. Module chỉ dời yêu cầu ở trần stock cũ (`CPU_GUARD_STALE_TOP=0` để tắt, `CPU_GUARD_FORCE_MAX=1` là chế độ cũ).

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Giá trị bình thường mà vẫn tụt thì giới hạn nằm ở firmware.

## Temproot

Khởi động lại hoàn toàn sẽ mất root; soft reboot (`/data/adb/ksud soft-reboot`) giữ root và OC.
