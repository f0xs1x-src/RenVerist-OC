[English](README.md) | [Bahasa Indonesia](README_ID.md) | [简体中文](README_zh_CN.md) | [繁體中文](README_zh_TW.md) | [日本語](README_ja.md) | [한국어](README_ko.md) | [Español](README_es.md) | [Português (BR)](README_pt_BR.md) | [Français](README_fr.md) | [Deutsch](README_de.md) | [Русский](README_ru.md) | [Türkçe](README_tr.md) | **Tiếng Việt**

# Bên trong module

`.ko` đi kèm chưa vá và được vá ngay trên máy. Cách dùng xem [README](../README_vi.md).

## Cấu trúc

| Đường dẫn | Chức năng |
|---|---|
| `customize.sh` | Kiểm tra máy, vá, chuyển cấu hình |
| `service.sh` | Nạp khi khởi động |
| `uninstall.sh` | Về stock và dọn dẹp |
| `scripts/apply_oc.sh`, `restore_oc.sh` | Áp dụng hoặc hoàn tác xung |
| `scripts/gpu_auto_volt` | Tính điện áp GPU |
| `scripts/oc_lib.sh` | Biến và hàm dùng chung |
| `scripts/verify.sh`, `selftest.sh`, `cpu_diag.sh` | Chẩn đoán |
| `config/` | Cài đặt, máy được phép, CRC bổ sung |
| `system/bin/kopatch` | Vá CRC và `vermagic` |
| `webroot/`, `state/` | WebUI, trạng thái và log |

## Cài đặt và khởi động

1. Kiểm tra mẫu máy và One UI, gom CRC từ module vendor và `extra_crcs.map` rồi vá.
2. Gỡ bản cũ nếu được, tắt thư mục trùng, chuyển cài đặt (trừ giới hạn an toàn).
3. Khi khởi động: kiểm tra, vá lại nếu kernel đổi, nạp (tối đa hai lần lỗi), apply nếu `AUTO_APPLY=1`.

## Cách áp dụng

GPU tăng từng 100 MHz. CPU làm tròn xuống bội 50 MHz, mỗi bước ghi cả xung và điện áp little. Có trần cứng.

## Dùng thủ công

```sh
M=/data/adb/modules/renverist-oc
su -c "sh $M/scripts/apply_oc.sh gpu"      # ignores the boot switches
su -c "sh $M/scripts/apply_oc.sh cpu"
su -c "sh $M/scripts/restore_oc.sh"
```

## Tương thích

CRC khớp không có nghĩa cấu trúc kernel khớp. Hãy chuẩn bị cách khôi phục.
