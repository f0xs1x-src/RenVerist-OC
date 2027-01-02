[English](PORT_NOTES_MT6789.md) | [Bahasa Indonesia](PORT_NOTES_MT6789_ID.md) | [简体中文](PORT_NOTES_MT6789_zh_CN.md) | [繁體中文](PORT_NOTES_MT6789_zh_TW.md) | [日本語](PORT_NOTES_MT6789_ja.md) | [한국어](PORT_NOTES_MT6789_ko.md) | [Español](PORT_NOTES_MT6789_es.md) | [Português (BR)](PORT_NOTES_MT6789_pt_BR.md) | [Français](PORT_NOTES_MT6789_fr.md) | [Deutsch](PORT_NOTES_MT6789_de.md) | [Русский](PORT_NOTES_MT6789_ru.md) | [Türkçe](PORT_NOTES_MT6789_tr.md) | **Tiếng Việt**

# Ghi chú kỹ thuật: Samsung MT6789 (One UI 9 / Linux 6.12)

Tài liệu này mô tả cơ chế bên trong. Cách sử dụng xem tại [`README_vi.md`](README_vi.md).

## Một `.ko` cho nhiều mẫu máy

Cùng một `overclock_mt6789.ko` dùng được cho mọi mẫu được hỗ trợ vì nó được điều chỉnh ngay trên điện thoại:

- Driver (`cpufreq-hw`, `gpufreq`, `fhctl`, GED) được tìm theo tên symbol, không theo địa chỉ cố định.
- `kopatch` ghi lại `vermagic` cho khớp với `uname -r` của điện thoại.
- CRC lấy từ các module trên điện thoại. `config/extra_crcs.map` bù phần thiếu.
- Nếu vẫn thiếu CRC, việc vá sẽ thất bại thay vì bỏ qua kiểm tra.
- Module có cả bảng phiên bản basic và extended, nên `kopatch` báo mỗi symbol được import hai lần (67 symbol, 134 mục).

Có thể khác nhau giữa các máy: bảng DVFS/OPP, AVS, bảng công suất và chính sách nhiệt. `patch_em_table()` chỉ đổi tần số của trạng thái cao nhất (không đổi `power`/`cost`) và không khôi phục khi gỡ tải.

`config/Module.symvers` chỉ dùng cho modpost khi build. CRC trong đó được thay khi cài đặt.

## Kiểm tra thiết bị mới

1. Chạy `scripts/verify.sh`. `state/load.log` phải hiện `re-patched OK` hoặc `module: loaded`.
2. Dump `cpu_lut_table`: cả `sw_freq(RAM)` và `hw_freq(MMIO)` đều phải `OK`.
3. Dump `gpu_signed_opp_table` để xem điện áp riêng của chip.
4. Với `AUTO_APPLY=0`, áp dụng thủ công một nấc trong khi theo dõi `dmesg` và nhiệt độ.

Các tham số nằm trong `/sys/module/overclock_mt6789/parameters/`.

## GPU

```text
base      = chip voltage extrapolated to 1.1 GHz from the runtime signed table
V(target) = base + ceil((target - 1.1 GHz) * step / 100 MHz)
```

- Bỏ qua hàng 0 vì OC đang chạy ghi đè lên nó.
- Bước tăng theo đường cong của chip, có giới hạn dưới và trên.
- Kết quả được làm tròn lên theo bước PMIC (625 raw, 1 raw = 10 uV).
- Nếu không có bảng lúc chạy, dùng bản chụp stock đối chiếu với các điểm neo của vendor.

## CPU

`apply_oc.sh` tăng xung theo từng nấc. Mỗi nấc ghi xung và điện áp cụm nhỏ trong một lần cập nhật LUT, sau đó tắt bộ ghi.

- **Little:** điện áp lấy từ hàng 1 và 3 của LUT.
- **Big:** giữ điện áp stock. `vproc12` do EEM/MCUPM quản lý, nên trường điện áp trong LUT không có tác dụng ở đó.

## Giới hạn đã biết

- Không có giao diện `/dev/mem` hay EEM/phyvolt, nên không chỉnh được bảng USRAM/EEM và điện áp cụm lớn.
- Chính sách nhiệt stock vẫn có thể hạ xung khi máy nóng.
- Đừng để `CPU_VOLT_WRITE_ENABLE=1` bật liên tục. Ghi lặp lại có thể làm hỏng LUT cho đến khi tắt nguồn hoàn toàn.
- Trường điện áp LUT (bit 28:12) chưa được xác minh trong mã nguồn.

## Cụm bị kẹt dưới mức đích

cpufreq tính lại `policy->max` từ các yêu cầu QoS. Một yêu cầu còn nằm ở mức trần stock cũ có thể giữ cụm thấp hơn xung OC một nấc.

- Module chỉ di chuyển các yêu cầu còn nằm ở giới hạn cũ. Khóa do bạn đặt và giới hạn nhiệt được giữ nguyên.
- Tắt bằng `CPU_GUARD_STALE_TOP=0`.
- Hành vi cũ ép `policy->max` là `CPU_GUARD_FORCE_MAX=1`.

```sh
P=/sys/module/overclock_mt6789/parameters
cat $P/cpu_limits   # qos_max_agg < target = something else is capping; lut0 != table0 = firmware rewrote the LUT
cat $P/oc_status    # qos=1 = QoS mode is on
```

Nếu cả hai đều bình thường mà cụm vẫn tụt xung, giới hạn nằm ở firmware. Gửi kèm đầu ra `cpu_limits` và `dmesg | grep overclock_mt6789` trong báo cáo.

## Temproot

Khởi động lại hoàn toàn sẽ mất root cho đến khi chạy lại temproot. Soft reboot (`/data/adb/ksud soft-reboot`) giữ root và OC đang chạy.
