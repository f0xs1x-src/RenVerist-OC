#!/system/bin/sh
# Read-only CPU diagnostics.
MODDIR="$(cd "$(dirname "$0")/.." 2>/dev/null && pwd)"
. "$MODDIR/scripts/oc_lib.sh"
C=/sys/devices/system/cpu/cpufreq

echo "== module (parameters)"
for k in cpu_oc_result cpu_little_target_khz cpu_big_target_khz cpu_opp_insert \
         cpu_guard_stale_top cpu_guard_force_max; do
    printf '%s=' "$k"; cat "$OC_PARAMS/$k" 2>/dev/null || echo "(n/a)"
done

echo
echo "== QoS requests (a MAX request sitting on the old stock top pins the cluster)"
cat "$OC_PARAMS/cpu_qos_dump" 2>/dev/null || echo "(cpu_qos_dump n/a: module not loaded or older build)"

for p in "$C"/policy*; do
    [ -d "$p" ] || continue
    echo
    echo "== $(basename "$p")"
    for f in cpuinfo_max_freq scaling_max_freq scaling_min_freq scaling_cur_freq \
             scaling_governor scaling_available_frequencies; do
        printf '%s: ' "$f"; cat "$p/$f" 2>/dev/null || echo "(n/a)"
    done
    echo "time_in_state (first rows):"
    head -n 4 "$p/stats/time_in_state" 2>/dev/null || echo "  (n/a)"
done

echo
echo "== kernel log"
dmesg 2>/dev/null | grep -i "overclock_mt6789" | tail -n 30
