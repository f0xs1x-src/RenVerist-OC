#!/system/bin/sh
# KernelSU action button: checks the whole module and saves a report to phone storage.
MODDIR="$(cd "$(dirname "$0")" 2>/dev/null && pwd)"
. "$MODDIR/scripts/oc_lib.sh"
oc_state_init

REPORT_DIR=/sdcard/Download/RenVerist
REPORT="$REPORT_DIR/renverist-$(date +%Y%m%d-%H%M%S).log"
mkdir -p "$REPORT_DIR" 2>/dev/null
{ : > "$REPORT"; } 2>/dev/null || REPORT="$OC_STATE_DIR/report.log"
: > "$REPORT"

PASS=0; FAIL=0; WARN=0
ISSUES=""

say()  { echo "$*"; echo "$*" >> "$REPORT"; }
note() { echo "$*" >> "$REPORT"; }
dump() { note "-- $1"; sed 's/^/   /' >> "$REPORT"; }
sec()  { say ""; say "== $* =="; }
pass() { PASS=$((PASS + 1)); say "[PASS] $*"; }
fail() { FAIL=$((FAIL + 1)); say "[FAIL] $*"; ISSUES="$ISSUES[FAIL] $*
"; }
warn() { WARN=$((WARN + 1)); say "[WARN] $*"; ISSUES="$ISSUES[WARN] $*
"; }
info() { say "[INFO] $*"; }
oc_say() { note "   $*"; }
rd() { [ -r "$1" ] && cat "$1" 2>/dev/null; }
rep_cpu() {
    _v="$(rd "$OC_PARAMS/$1")"
    case "$_v" in ''|*[!0-9]*|4294967295) return 1 ;; esac
    echo "$_v"
}
cfg() { sed -n "s/^$1=//p" "$OC_CONFIG" 2>/dev/null | tail -n 1; }

now_cs() {
    read -r u _ < /proc/uptime
    i="${u%.*}"; f="${u#*.}"; f="${f%${f#??}}"; f="${f#0}"; [ -n "$f" ] || f=0
    echo $((i * 100 + f))
}

rd() { [ -r "$1" ] && cat "$1" 2>/dev/null; }
rep_cpu() {
    _v="$(rd "$OC_PARAMS/$1")"
    case "$_v" in ''|*[!0-9]*|4294967295) return 1 ;; esac
    echo "$_v"
}

guard_pid() {
    for d in /proc/[0-9]*; do
        read -r c 2>/dev/null < "$d/comm" || continue
        [ "$c" = oc_mt6789_guard ] && { echo "${d#/proc/}"; return; }
    done
}

oc_active() {
    c="$(sed -n '2p' "$OC_STATE" 2>/dev/null)"
    [ -n "$c" ] && [ "$c" != none ]
}

check_device() {
    sec "Device"
    say "Model  : $(getprop ro.product.model)"
    say "One UI : $(getprop ro.build.version.oneui) (Android $(getprop ro.build.version.release))"
    say "Kernel : $(uname -r)"
    say "Module : $(sed -n 's/^version=//p' "$MODDIR/module.prop") ($(oc_disk_build))"
    note "build : $(getprop ro.build.display.id)"
    note "ksu   : ${KSU_VER:-unknown} ${KSU_VER_CODE:-}"
    note "power : $(rd /sys/class/power_supply/battery/capacity)% $(rd /sys/class/power_supply/battery/status)"
    if oc_load_profile "$MODDIR/config/device_profile.prop" && oc_check_target; then
        pass "device and One UI supported"
    else
        fail "device or One UI not supported"
    fi
}

check_files() {
    sec "Files"
    bad=0
    for f in module.prop banner.png action.sh customize.sh service.sh uninstall.sh \
             config/config.prop config/device_profile.prop config/extra_crcs.map \
             scripts/oc_lib.sh scripts/apply_oc.sh scripts/restore_oc.sh scripts/verify.sh \
             system/bin/gpuvolt system/bin/kopatch webroot/index.html overclock_mt6789.ko; do
        [ -e "$MODDIR/$f" ] || { fail "missing: $f"; bad=1; }
    done
    for f in action.sh customize.sh service.sh uninstall.sh scripts/*.sh; do
        sh -n "$MODDIR/$f" 2>/dev/null || { [ -e "$MODDIR/$f" ] && fail "syntax error: $f"; bad=1; }
    done
    for f in system/bin/gpuvolt system/bin/kopatch; do
        [ ! -e "$MODDIR/$f" ] || [ -x "$MODDIR/$f" ] || { fail "not executable: $f"; bad=1; }
    done
    [ "$bad" = 0 ] && pass "all module files present and valid"
}

check_config() {
    sec "Config"
    grep -v -e '^[[:space:]]*#' -e '^[[:space:]]*$' "$OC_CONFIG" 2>/dev/null | dump "config.prop"
    if grep -v -e '^[[:space:]]*#' -e '^[[:space:]]*$' "$OC_CONFIG" 2>/dev/null |
            grep -qv '^[A-Z_0-9]*=-\{0,1\}[0-9]*$'; then
        fail "config.prop has a line that is not KEY=NUMBER"
    else
        pass "config.prop format"
    fi
    for k in AUTO_APPLY GPU_TARGET_KHZ CPU_LITTLE_TARGET_KHZ CPU_BIG_TARGET_KHZ; do
        [ -n "$(cfg $k)" ] || fail "config key missing: $k"
    done
}

check_boot() {
    sec "Load and patch"
    flashed="$(rd "$OC_STATE_DIR/flashed_kernel")"
    if [ "$flashed" = "$(uname -r)" ]; then
        pass ".ko patched for this kernel"
    else
        fail ".ko patched for '${flashed:-none}', not this kernel"
    fi
    "$OC_KOPATCH" info "$MODDIR/overclock_mt6789.ko" 2>&1 | dump "kopatch info"
    n="$(rd "$OC_STATE_DIR/boot_attempts")"
    case "$n" in
        ''|*[!0-9]*|0) pass "no failed load attempts" ;;
        *) warn "failed load attempts: $n (loading stops at 2)" ;;
    esac
    [ -f "$OC_STATE_DIR/reboot_required" ] && warn "reboot needed to load the installed build"
    [ -f "$OC_STATE_DIR/apply_pending" ] && info "boot apply is still in its 180 s check"
    tail -n 60 "$OC_LOG" 2>/dev/null | dump "load.log (last 60)"
}

check_module() {
    sec "Kernel module"
    if ! oc_is_loaded; then
        fail "module is not loaded"
        return 1
    fi
    pass "module loaded"
    if [ "$(oc_disk_build)" != unknown ] && [ "$(oc_loaded_build)" != "$(oc_disk_build)" ]; then
        warn "loaded build differs from installed build"
    fi
    for p in gpu_oc_result cpu_oc_result; do
        r="$(rd "$OC_PARAMS/$p")"
        case "$r" in
            OK*) pass "$p: $r" ;;
            ERR*|FAIL*) fail "$p: $r" ;;
            *) info "$p: ${r:-nothing applied yet}" ;;
        esac
    done
    for p in oc_status cpu_limits gpu_opp_table cpu_lut_table gpu_signed_opp_table; do
        rd "$OC_PARAMS/$p" | head -n 16 | dump "$p"
    done
    return 0
}

check_cpu() {
    sec "CPU clocks"
    for p in /sys/devices/system/cpu/cpufreq/policy*; do
        note "   ${p##*/} cur=$(rd $p/scaling_cur_freq) max=$(rd $p/scaling_max_freq) hw=$(rd $p/cpuinfo_max_freq) gov=$(rd $p/scaling_governor)"
    done
    if ! oc_active; then info "CPU overclock not active"; return; fi
    for c in little big; do
        n="$(rep_cpu cpu_${c}_rep_cpu)" || { warn "no CPU policy for $c cores"; continue; }
        want="$(rd "$OC_PARAMS/cpu_${c}_target_khz")"
        got="$(rd /sys/devices/system/cpu/cpufreq/policy$n/cpuinfo_max_freq)"
        saved="$(cfg CPU_$([ $c = little ] && echo LITTLE || echo BIG)_TARGET_KHZ)"
        if [ "$want" != "$got" ]; then
            fail "$c cores: asked $want kHz, running max is $got kHz"
        elif [ "$saved" != "$got" ]; then
            warn "$c cores: saved $saved kHz, applied $got kHz"
        else
            pass "$c cores at $got kHz"
        fi
    done
}

check_gpu() {
    sec "GPU clock"
    top="$(sed -n 's/.*freq: *\([0-9]*\).*/\1/p' /proc/gpufreqv2/gpu_working_opp_table 2>/dev/null | head -n 1)"
    hz="$(rd /sys/class/devfreq/13000000.mali/max_freq)"
    if [ -z "$top" ] || [ -z "$hz" ]; then
        warn "cannot read the GPU clock (gpufreq or devfreq node missing)"
        return
    fi
    if [ "$((hz / 1000))" = "$top" ]; then
        pass "GPU max $top kHz, same value shown to apps"
    else
        warn "GPU max is $top kHz but apps see $((hz / 1000)) kHz"
    fi
}

check_autovolt() {
    sec "GPU auto-voltage"
    if [ -f "$MODDIR/state/gpu_stock_anchor" ] || [ -f "$MODDIR/gpu_stock_anchor" ]; then
        for a in "$MODDIR/state/gpu_stock_anchor" "$MODDIR/gpu_stock_anchor"; do
            [ -f "$a" ] && { note "-- gpu_stock_anchor (${a#$MODDIR/}): $(cat "$a" 2>/dev/null)"; break; }
        done
    else
        note "-- gpu_stock_anchor: missing"
    fi
    table=""
    for t in "$MODDIR/state/gpu_stock_table" "$MODDIR/gpu_stock_table"; do
        [ -f "$t" ] && { table="$t"; break; }
    done
    if [ -n "$table" ]; then
        note "-- gpu_stock_table (${table#$MODDIR/}, freq stock_volt ...)"
        while read -r l; do note "   $l"; done < "$table"
        pass "stock snapshot exists"
    else
        warn "no gpu_stock_table (snapshot is taken on the first apply while the GPU is still stock)"
    fi
    prev=0; mono=1; shape=1
    for k in 1000000 1100000 1150000 1200000 1300000 1400000 1500000 1600000 1650000 1700000; do
        v="$("$MODDIR/system/bin/gpuvolt" --freq "$k" --explain 2>&1 | tr '\n' ' ')"
        note "   $k -> $v"
        v="$("$MODDIR/system/bin/gpuvolt" --freq "$k" 2>/dev/null)"
        case "$v" in
            ''|*[!0-9]*) shape=0 ;;
            *)
                [ "$v" -ge 80000 ] && [ "$v" -le 115000 ] || shape=0
                [ $((v % 625)) -eq 0 ] || shape=0
                [ "$v" -ge "$prev" ] || mono=0
                prev="$v"
                ;;
        esac
    done
    [ "$shape" = 1 ] && pass "derived voltages in range and on the 625 raw step" || fail "derived GPU voltage out of range or off-step"
    [ "$mono" = 1 ] && pass "derived GPU voltage is monotonic" || fail "derived GPU voltage not monotonic"
    r="$("$MODDIR/system/bin/gpuvolt" --freq 1700000 2>&1 | tr '\n' ' ')"
    case "$r" in ''|ERR:*|*[!0-9]*) fail "1.7 GHz should return a raw voltage: $r" ;; *) pass "1.7 GHz accepted ($r raw)" ;; esac
    r="$("$MODDIR/system/bin/gpuvolt" --freq 1800000 --explain 2>&1 | tr '\n' ' ')"
    case "$r" in ERR:*) pass "1.8 GHz refused: $r" ;; *) fail "1.8 GHz should be refused: $r" ;; esac
    r="$("$MODDIR/system/bin/gpuvolt" --freq 999999 --explain 2>&1 | tr '\n' ' ')"
    case "$r" in ERR:*) pass "below 1.0 GHz refused: $r" ;; *) fail "below 1.0 GHz should be refused: $r" ;; esac
    flush
}

check_guardian() {
    sec "Guardian thread wake-ups"
    pid="$(guard_pid)"
    if [ -z "$pid" ]; then fail "oc_mt6789_guard thread not found"; return; fi
    pass "guardian thread pid $pid"
    a="$(sed -n 's/^voluntary_ctxt_switches:[[:space:]]*//p' /proc/$pid/status)"
    t0="$(now_cs)"; sleep 12
    b="$(sed -n 's/^voluntary_ctxt_switches:[[:space:]]*//p' /proc/$pid/status)"
    t1="$(now_cs)"
    case "$a$b" in ''|*[!0-9]*) warn "could not read context switches"; return ;; esac
    ms=$(( (t1 - t0) * 10 ))
    rate10=$(( (b - a) * 10000 / ms ))
    state=idle; oc_active && state=active
    note "state=$state wakeups=$((b - a)) in ${ms} ms -> $((rate10 / 10)).$((rate10 % 10))/s"
    if [ "$state" = idle ]; then
        note "expected about 0.5/s (2000 ms idle interval)"
        [ "$rate10" -le 12 ] && pass "idle wake-up rate low" || warn "idle rate higher than expected"
    else
        note "expected about 4/s (250 ms active interval)"
        if [ "$rate10" -ge 20 ] && [ "$rate10" -le 80 ]; then pass "active wake-up rate as expected"
        else warn "active rate outside 2-8/s"; fi
    fi
    flush
}

check_drift() {
    sec "Drift recovery (does the guardian re-pin policy max?)"
    lc="$(rep_cpu cpu_little_rep_cpu)" || { warn "module has no CPU policy mapping; drift test skipped"; return; }
    p=/sys/devices/system/cpu/cpufreq/policy$lc
    if ! oc_active; then info "CPU overclock not active, skipped"; return; fi
    orig="$(rd $p/scaling_max_freq)"
    case "$orig" in ''|*[!0-9]*) warn "cannot read scaling_max_freq"; return ;; esac
    echo 1500000 > $p/scaling_max_freq 2>/dev/null
    t0="$(now_cs)"; rec=-1; n=0
    while [ $n -lt 300 ]; do
        v="$(rd $p/scaling_max_freq)"
        if [ "$v" = "$orig" ]; then rec=$(( ($(now_cs) - t0) * 10 )); break; fi
        sleep 0.02; n=$((n + 1))
    done
    if [ "$rec" -ge 0 ]; then
        note "scaling_max_freq pushed to 1500000, guardian restored $orig after ~${rec} ms"
        [ "$rec" -le 700 ] && pass "recovered quickly (${rec} ms)" || warn "slow recovery (${rec} ms)"
    else
        warn "not restored within ~6 s (guardian did not re-pin); restoring by hand"
    fi
    echo "$orig" > $p/scaling_max_freq 2>/dev/null
    note "scaling_max_freq now $(rd $p/scaling_max_freq)"
    flush
}

check_logs() {
    sec "Kernel log"
    log="$(dmesg 2>/dev/null)"
    n="$(echo "$log" | grep -ciE 'overclock_mt6789.*(disagrees|unknown symbol|version magic)|no symbol version')"
    [ "$n" = 0 ] && pass "no symbol or vermagic errors" || fail "symbol or vermagic errors: $n lines"
    n="$(echo "$log" | grep -ciE 'mali.*(fault|0x4002)|gpu.*reset')"
    [ "$n" = 0 ] && pass "no GPU faults" || warn "GPU fault or reset lines: $n"
    n="$(echo "$log" | grep -cE 'Kernel panic|Internal error: Oops|BUG: ')"
    [ "$n" = 0 ] && pass "no kernel crash lines" || fail "kernel crash lines: $n"
    echo "$log" | grep -iE 'overclock_mt6789|mali|gpufreq|cpufreq|mcupm|panic|Oops|BUG:|fault' | tail -n 80 | dump "dmesg"
    for f in /sys/fs/pstore/console-ramoops*; do
        [ -r "$f" ] && grep -iE 'overclock_mt6789|panic|Oops|BUG:' "$f" | tail -n 40 | dump "previous boot: ${f##*/}"
    done
}

say "RenVerist diagnostics, $(date '+%Y-%m-%d %H:%M:%S')"
say "This takes about 20 seconds."
check_device
check_files
check_config
check_boot
if check_module; then
    check_cpu
    check_gpu
    check_autovolt
    check_guardian
    check_drift
fi
check_logs

sec "Summary"
say "PASS $PASS   WARN $WARN   FAIL $FAIL"
if [ -n "$ISSUES" ]; then
    say ""
    printf '%s' "$ISSUES" | while read -r l; do say "$l"; done
else
    say "No problems found."
fi
say ""
say "Report saved to:"
say "$REPORT"
sync
exit 0
