#!/system/bin/sh
# Restore stock, unload, and remove module files.
MODDIR=${0%/*}
[ -f "$MODDIR/scripts/oc_lib.sh" ] && . "$MODDIR/scripts/oc_lib.sh"
if command -v oc_try_unload >/dev/null 2>&1; then
    oc_try_unload || echo "overclock_mt6789: kernel module still in memory, reboot to clear it" >> /data/local/tmp/renverist_uninstall.log 2>/dev/null
fi

rm -f /data/local/tmp/overclock_mt6789.ko \
      /data/local/tmp/overclock_mt6789.ko.patched /data/local/tmp/oc_selftest.log \
      /data/local/tmp/.oc_bench_stock /data/local/tmp/.oc_bench_oc 2>/dev/null

MODID="${MODDIR##*/}"
[ -n "$MODID" ] && rm -rf "/data/adb/modules_update/$MODID" 2>/dev/null
rm -f "$MODDIR/overclock_mt6789.ko" "$MODDIR/overclock_mt6789.ko".* 2>/dev/null
rm -rf "$MODDIR/config" "$MODDIR/bin" "$MODDIR/webroot" "$MODDIR/lib" \
       "$MODDIR/scripts" "$MODDIR/state" "$MODDIR/system" 2>/dev/null

for _f in build_id service.sh customize.sh apply_oc.sh restore_oc.sh gpu_auto_volt \
          verify.sh selftest.sh common.sh applied_state boot_attempts flashed_kernel \
          installed_build reboot_required load.log selftest.log gpu_stock_anchor \
          gpu_stock_table overclock_mt6789.ko.patched overclock_mt6789.ko.tmp; do
    rm -f "$MODDIR/$_f" 2>/dev/null
done
sync
exit 0
