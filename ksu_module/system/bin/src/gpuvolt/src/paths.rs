use std::env;
use std::path::{Path, PathBuf};

pub const MOD_NAME: &str = "overclock_mt6789";

pub struct Paths {
    pub state_dir: PathBuf,
    pub params_dir: PathBuf,
    pub config: PathBuf,
    pub anchor: PathBuf,
    pub table: PathBuf,
    pub anchor_old: PathBuf,
    pub table_old: PathBuf,
}

fn moddir_from_exe(exe: &Path) -> Option<PathBuf> {
    let exe = if exe.is_absolute() {
        exe.to_path_buf()
    } else {
        env::current_dir().ok()?.join(exe)
    };
    let exe = exe.canonicalize().unwrap_or(exe);
    exe.ancestors().nth(3).map(Path::to_path_buf)
}

impl Paths {
    pub fn signed_sources(&self) -> Vec<PathBuf> {
        vec![
            PathBuf::from("/proc/gpufreqv2/gpu_signed_opp_table"),
            self.params_dir.join("gpu_signed_opp_table"),
            PathBuf::from("/proc/gpufreq/gpu_signed_opp_table"),
        ]
    }

    pub fn working_sources(&self) -> Vec<PathBuf> {
        vec![
            PathBuf::from("/proc/gpufreqv2/gpu_working_opp_table"),
            PathBuf::from("/proc/gpufreq/gpu_working_opp_table"),
            self.params_dir.join("gpu_opp_table"),
        ]
    }

    pub fn new() -> Self {
        let moddir = env::current_exe()
            .ok()
            .and_then(|p| moddir_from_exe(&p))
            .or_else(|| {
                env::args_os()
                    .next()
                    .and_then(|a| moddir_from_exe(Path::new(&a)))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        let state_dir = moddir.join("state");
        Self {
            params_dir: PathBuf::from(format!("/sys/module/{}/parameters", MOD_NAME)),
            config: moddir.join("config/config.prop"),
            anchor: state_dir.join("gpu_stock_anchor"),
            table: state_dir.join("gpu_stock_table"),
            anchor_old: moddir.join("gpu_stock_anchor"),
            table_old: moddir.join("gpu_stock_table"),
            state_dir,
        }
    }
}
