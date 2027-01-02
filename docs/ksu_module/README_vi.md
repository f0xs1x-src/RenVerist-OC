[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | **Tiếng Việt**

# Cấu trúc bên trong module

Nội dung của module KernelSU. `overclock_mt6789.ko` đi kèm ở dạng chưa vá và được vá trên điện thoại. Cách sử dụng xem [README chính](../README_vi.md).

## Bố cục

| Đường dẫn | Chức năng |
|---|---|
| `customize.sh` | Kiểm tra thiết bị, vá `.ko` và chuyển cấu hình khi cài đặt |
| `service.sh` | Nạp mọi thứ khi khởi động |
| `uninstall.sh` | Khôi phục stock và dọn các tệp của module |
| `scripts/apply_oc.sh` | Áp dụng hồ sơ GPU/CPU |
| `scripts/restore_oc.sh` | Đưa xung về stock |
| `system/bin/gpuvolt` | Tính điện áp GPU (build từ Rust trong `system/bin/src/gpuvolt` bằng Cargo) |
| `scripts/oc_lib.sh` | Biến và hàm dùng chung |
| `action.sh`, `scripts/verify.sh`, `cpu_diag.sh` | Chẩn đoán |
| `config/config.prop` | Cài đặt xung, điện áp và khởi động |
| `config/device_profile.prop` | Mẫu máy và phiên bản One UI được phép |
| `config/extra_crcs.map` | CRC dự phòng cho các symbol không module nào trên máy import |
| `system/bin/kopatch` | Vá CRC và `vermagic` |
| `system/bin/src/` | Mã nguồn `kopatch` và `gpuvolt`, không đóng gói kèm |
| `webroot/` | WebUI đã build |
| `state/` | Trạng thái chạy và nhật ký |

## Cài đặt

1. Kiểm tra mẫu máy và phiên bản chính của One UI. Nếu `EXPECTED_MODELS` thiếu hoặc rỗng, thiết bị bị từ chối.
2. Thu thập CRC của symbol từ `/system_dlkm/lib/modules`, `/vendor/lib/modules` và `/vendor_dlkm/lib/modules`. `extra_crcs.map` chỉ bù phần thiếu.
3. Vá CRC và ghi lại `vermagic` cho khớp `uname -r`. Dừng cài đặt nếu có symbol không có CRC.
4. Xử lý bản build cũ: gỡ tải nếu được (nếu không thì yêu cầu khởi động lại), tắt các thư mục module trùng và xóa bản sao rơi rớt.
5. Giữ các lựa chọn của bạn từ `config.prop` cũ (xung, công tắc khởi động, tinh chỉnh điện áp). Bước tăng và giới hạn an toàn luôn lấy từ tệp mới.

## Khởi động

1. Kiểm tra lại thiết bị và vá lại nếu kernel đã đổi.
2. Đợi Android và `gpufreqv2`.
3. Nạp module. Sau hai lần thất bại thì dừng.
4. Chạy `apply_oc.sh`, chỉ áp dụng khi `AUTO_APPLY=1`.

Với `ADVANCED_PRESETS=0`, nếu lúc khởi động gặp xung Advanced thì hạ về mức an toàn hơn. Tệp cấu hình không bị sửa. Chạy `gpu` hoặc `cpu` thủ công sẽ bỏ qua cơ chế này.

## Cách áp dụng hoạt động

- Xung GPU tăng theo nấc 100 MHz và đến đúng mức đích.
- Xung CPU tăng theo nấc 50 MHz và đến đúng mức đích. Mỗi nấc ghi cùng lúc xung và điện áp cụm nhỏ, rồi tắt bộ ghi điện áp.
- GPU và cả hai cụm CPU đều có mức trần cứng.
- `applied_state` gắn với module đang nạp, nên cùng giá trị không bị ghi hai lần.

## Sử dụng thủ công

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Khả năng tương thích

CRC đã vá không có nghĩa là bố cục struct của kernel khớp. Bản build kernel khác vẫn có thể làm máy treo, hãy chuẩn bị sẵn cách khôi phục.
