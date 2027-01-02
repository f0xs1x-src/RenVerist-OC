[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | **Tiếng Việt**

![RenVerist](../ksu_module/banner.png)

# RenVerist

Ép xung GPU và CPU cho điện thoại Samsung dùng MediaTek MT6789 (Helio G99), One UI 9 và Linux 6.12. Đây là module KernelSU, đổi xung ngay trong WebUI.

> [!WARNING]
> Module ép nạp mã kernel ghi thẳng vào cấu trúc kernel và thanh ghi phần cứng. Có thể treo, khởi động lại, mất dữ liệu, quá nhiệt hoặc bootloop. Bạn tự chịu rủi ro.

## Thiết bị hỗ trợ

| Model | Device |
|---|---|
| `SM-A075*` | Galaxy A07 4G |
| `SM-A155*` | Galaxy A15 4G |
| `SM-A165*` | Galaxy A16 4G |
| `SM-A175*` | Galaxy A17 4G |
| `SM-A245*` | Galaxy A24 4G |

SoC và driver giống nhau, nhưng bảng DVFS, biên điện áp và nhiệt có thể khác, kể cả giữa hai máy cùng mẫu.

## Cài đặt

1. Tải `renverist-oc.zip` từ release hoặc CI.
2. Trong KernelSU Manager, vào **Mô-đun > Cài từ bộ nhớ** và chọn file zip.
3. Khởi động lại (dùng temproot thì soft reboot là được).
4. Mở WebUI của module từ KernelSU Manager.

Trình cài kiểm tra mẫu máy và One UI rồi vá `.ko` cho khớp kernel. Kernel đổi thì sẽ vá lại lúc khởi động.

## Riêng cho temproot

Ở chế độ temproot, cách cập nhật và gỡ khác với root thông thường:

### Cập nhật

1. Tải `renverist-oc-latest.zip` từ release hoặc CI.
2. Trong KernelSU Manager, vào **Mô-đun > Cài từ bộ nhớ** và chọn file zip mới.
3. Soft reboot, xong thì **khởi động lại hoàn toàn**.
4. Chạy lại temproot rồi soft reboot.

### Gỡ cài đặt

1. Trong KernelSU Manager, vào **Mô-đun > `RenVerist`**, tắt rồi gỡ.
2. Soft reboot, xong thì **khởi động lại hoàn toàn**.
3. Chạy lại temproot rồi soft reboot.

Vì sao phải làm vậy? Khi Android đang chạy thì không thể thay hay gỡ module kernel (`.ko`), nên cần khởi động lại.

## Cách dùng

| Điều khiển | Chức năng |
|---|---|
| GPU | Chọn preset hoặc nhập xung rồi bấm **Apply GPU** |
| CPU | Chọn preset little và big rồi bấm **Apply CPU** |
| Apply on boot | Áp dụng lại cấu hình mỗi lần khởi động |
| Restore stock | Về stock đến lần apply hoặc khởi động sau |
| Advanced presets | Mở khóa xung cao hơn |

Xung chỉ được lưu khi áp dụng thành công.

> [!CAUTION]
> Đừng đẩy cả GPU và CPU lên cao khi tải nặng kéo dài. Máy có thể reset đột ngột và WebUI không chặn việc này.

## Cấu hình

Cài đặt nằm ở `config/config.prop` (thường trong `/data/adb/modules/renverist-oc/`).

| Khóa | Chức năng |
|---|---|
| `AUTO_APPLY` | Công tắc chính áp dụng khi khởi động |
| `AUTO_GPU`, `AUTO_CPU` | Phần nào được áp dụng khi khởi động |
| `ADVANCED_PRESETS` | Cho phép xung Advanced khi khởi động |
| `GPU_TARGET_KHZ` | Xung GPU |
| `CPU_LITTLE_TARGET_KHZ`, `CPU_BIG_TARGET_KHZ` | Xung CPU |
| `GPU_VOLT_OFFSET_RAW` | Tinh chỉnh điện áp GPU |
| `CPU_VOLT_OFFSET_RAW` | Tinh chỉnh điện áp little |
| `GPU_FAULT_GUARD` | Về stock nếu có lỗi Mali |

Mẫu máy được phép và kiểm tra One UI đặt trong `config/device_profile.prop`.

## Điện áp

Đơn vị raw là 10 uV (`80625` = 806.25 mV).

GPU và little tính từ bảng của chính chip, big giữ stock.

Muốn undervolt GPU? Giảm `GPU_VOLT_OFFSET_RAW` mỗi lần 625, stress test 10-15 phút và tìm lỗi Mali trong `dmesg`. Có lỗi thì lùi hai bước. Để `AUTO_APPLY=0` khi thử. Dùng hằng ngày nên chọn preset thấp.

## Chẩn đoán và khôi phục

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/verify.sh"
su -c "tail -n 80 $M/state/load.log"
su -c "sh $M/scripts/restore_oc.sh"          # add gpu or cpu to restore just one
```

Để chẩn đoán lỗi, bấm **Action** trên mô-đun trong trình quản lý. Mỗi mục được đánh dấu PASS, WARN hoặc FAIL, báo cáo lưu tại `Download/RenVerist/`. Hãy đính kèm khi báo lỗi.

- Áp dụng thành công sẽ hiện `OK:` trong `gpu_oc_result` và `cpu_oc_result`.
- Nếu máy không trụ được 180 giây sau khi apply lúc khởi động, `AUTO_APPLY` thành `0`.
- Nạp lỗi hai lần thì module dừng thử. Sửa lỗi rồi xóa `state/boot_attempts`.
- Nếu `.ko` không gỡ được, tắt module và khởi động lại.

## Build

Chạy workflow **Build** với `uname -r` ở ô `kernel_release`, hoặc tự build với cây kernel đã chuẩn bị (`CONFIG_KALLSYMS_ALL=y`):

```sh
make KDIR=~/OSS/common WORKSPACE=~/OSS
make check-clang KDIR=~/OSS/common WORKSPACE=~/OSS
(cd webui && npm install && npm run build)
```

Symbol kernel mới phải thêm vào `config/Module.symvers`.

## Tài liệu khác

- [Bên trong module](ksu_module/README_vi.md)
- [Ghi chú kỹ thuật](PORT_NOTES_MT6789_vi.md)
- [Ghi công](CREDITS_vi.md)

## Báo lỗi

Mở issue hoặc nhắn [@f0xs1xsrc](https://t.me/f0xs1xsrc), kèm mẫu máy, bản One UI, `uname -r`, phiên bản module, kết quả `verify.sh`, 80 dòng cuối `load.log`, `cpu_lut_table` và cách tái hiện.

## Giấy phép

GPL-2.0, xem [`LICENSE`](../LICENSE). Mã nguồn kernel tại [Samsung Open Source](https://opensource.samsung.com/uploadSearch?searchValue=SM-A075F).
