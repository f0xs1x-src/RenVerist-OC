#!/system/bin/sh
# Usage: restore_oc.sh [gpu|cpu]. Exit 3 on failure.
MODDIR="$(cd "$(dirname "$0")/.." 2>/dev/null && pwd)"
[ -f "$MODDIR/scripts/oc_lib.sh" ] || { echo "ERR: scripts/oc_lib.sh missing, reinstall the module"; exit 1; }
. "$MODDIR/scripts/oc_lib.sh"
oc_state_init
cfgval() { sed -n "s/^$1=//p" "$OC_CONFIG" 2>/dev/null | tail -n 1; }

rc=0
fail() { rc=3; echo "ERR: $*"; log "ERR: $*"; }

log() {
    echo "$(date '+%Y-%m-%d %H:%M:%S') [restore] $*" >> "$OC_LOG" 2>/dev/null
}

if [ ! -d "$OC_PARAMS" ]; then
    log "module parameters are missing; not loaded"
    exit 1
fi

oc_lock_acquire || { echo "ERR: another apply/restore is still running"; exit 3; }
trap 'oc_lock_release' EXIT
mode="${1:-both}"
case "$mode" in
    ''|both) do_gpu=1; do_cpu=1 ;;
    gpu)     do_gpu=1; do_cpu=0 ;;
    cpu)     do_gpu=0; do_cpu=1 ;;
    *)
        log "unknown restore mode '$mode'"
        exit 1
        ;;
esac

prev_gpu="$(sed -n '1p' "$OC_STATE" 2>/dev/null)"
prev_cpu="$(sed -n '2p' "$OC_STATE" 2>/dev/null)"
[ -n "$prev_gpu" ] || prev_gpu=none
[ -n "$prev_cpu" ] || prev_cpu=none
if [ "$do_gpu" = "1" ]; then
    echo 0 > "$OC_PARAMS/gpu_target_khz"
    echo 1 > "$OC_PARAMS/gpu_oc_apply"
    gres="$(cat "$OC_PARAMS/gpu_oc_result" 2>/dev/null)"
    log "GPU: $gres"
    case "$gres" in OK:*) ;; *) fail "GPU restore failed: $gres" ;; esac
    prev_gpu=none
fi

if [ "$do_cpu" = "1" ]; then
    echo 0 > "$OC_PARAMS/cpu_volt_reassert"
    echo 0 > "$OC_PARAMS/cpu_volt_write_enable"
    echo 1 > "$OC_PARAMS/cpu_volt_follow"
    echo 0 > "$OC_PARAMS/cpu_little_volt_raw"
    echo 0 > "$OC_PARAMS/cpu_big_volt_raw"
    echo 0 > "$OC_PARAMS/cpu_little_target_khz"
    echo 0 > "$OC_PARAMS/cpu_big_target_khz"
    echo 1 > "$OC_PARAMS/cpu_oc_apply"
    cres="$(cat "$OC_PARAMS/cpu_oc_result" 2>/dev/null)"
    case "$cres" in OK:*) ;; *) fail "CPU restore failed: $cres" ;; esac
    if [ "$(cfgval CPU_RESTORE_VOLT)" = "1" ]; then
        echo 1 > "$OC_PARAMS/cpu_volt_write_enable"
        echo 1 > "$OC_PARAMS/cpu_oc_apply"
        echo 0 > "$OC_PARAMS/cpu_volt_write_enable"
        cres="$(cat "$OC_PARAMS/cpu_oc_result" 2>/dev/null)"
        case "$cres" in OK:*) ;; *) fail "CPU voltage restore failed: $cres" ;; esac
    else
        log "CPU: LUT voltage left as last written until the next reboot (CPU_RESTORE_VOLT=0)"
    fi
    echo 0 > "$OC_PARAMS/cpu_volt_reassert"
    log "CPU: $cres"
    prev_cpu=none

    sr="$(cfgval CPU_STATS_REFRESH)"
    if [ "${sr:-1}" = "1" ] && [ -d "$OC_PARAMS" ]; then
        echo 1 > "$OC_PARAMS/cpu_stats_refresh" 2>/dev/null
        echo 2 > "$OC_PARAMS/cpu_stats_refresh" 2>/dev/null
    fi
fi

printf '%s\n%s\n%s\n' "$prev_gpu" "$prev_cpu" "$(oc_instance_key 2>/dev/null)" > "$OC_STATE" 2>/dev/null
exit "$rc"
