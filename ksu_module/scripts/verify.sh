#!/system/bin/sh
# Quick status check (run as root).
MODDIR="$(cd "$(dirname "$0")/.." 2>/dev/null && pwd)"
. "$MODDIR/scripts/oc_lib.sh"

if oc_is_loaded; then
    echo "module: loaded"
else
    echo "module: NOT loaded"
fi

for p in gpu_oc_result cpu_oc_result; do
    if [ -f "$OC_PARAMS/$p" ]; then
        echo "$p=$(cat "$OC_PARAMS/$p")"
    fi
done

echo "gpu OPP:"
[ -f "$OC_PARAMS/gpu_opp_table" ] && head -4 "$OC_PARAMS/gpu_opp_table"

echo "cpu max:"
for f in /sys/devices/system/cpu/cpufreq/policy*/scaling_max_freq; do
    [ -f "$f" ] && echo "$(basename "$(dirname "$f")")=$(cat "$f")"
done
