use sysinfo::System;
use vuretro_core::model::MachineInfo;
use vuretro_core::ports::Machine;

/// Reads processor, cores and memory of the computer the app runs on.
pub struct SysMachine;

impl Machine for SysMachine {
    fn info(&self) -> MachineInfo {
        let mut sys = System::new();
        sys.refresh_memory();
        sys.refresh_cpu_all();
        let cpu_name = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| "unknown processor".to_string());
        // logical cores, so a 4-core CPU with hyper-threading counts as 8
        let cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1);
        MachineInfo {
            cpu_name,
            cpu_cores,
            ram_gb: sys.total_memory() as f32 / (1024.0 * 1024.0 * 1024.0),
            os: System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_string()),
        }
    }
}

/// The graphics of the computer, as far as it decides what draws a game's Direct3D.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graphics {
    /// An Apple chip (M1 and later): its GPU is the one that MoltenVK and Metal are built for.
    pub apple_silicon: bool,
    /// The name of the graphics chip ("Apple M5 Pro", "AMD Radeon Pro 5500M"…), empty if unknown.
    pub gpu: String,
}

/// The graphics of this computer (on a Mac, asks `system_profiler`; elsewhere only the chip
/// family is known).
pub fn graphics() -> Graphics {
    let text = if cfg!(target_os = "macos") {
        std::process::Command::new("/usr/sbin/system_profiler")
            .arg("SPDisplaysDataType")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    } else {
        String::new()
    };
    graphics_from(std::env::consts::ARCH, &text)
}

/// The graphics from the chip family (`std::env::consts::ARCH`) and the text of
/// `system_profiler SPDisplaysDataType`. The first graphics chip listed is the one that counts.
pub fn graphics_from(arch: &str, profiler: &str) -> Graphics {
    let gpu = profiler
        .lines()
        .find_map(|l| l.trim().strip_prefix("Chipset Model:"))
        .map(|g| g.trim().to_string())
        .unwrap_or_default();
    // an app built for Intel runs on an Apple chip through Rosetta and then sees `x86_64`: the
    // name of the GPU is the truth
    Graphics {
        apple_silicon: gpu.starts_with("Apple") || (gpu.is_empty() && arch == "aarch64"),
        gpu,
    }
}

/// Whether this process runs translated by Rosetta (`sysctl.proc_translated` is 1).
pub fn translated() -> bool {
    if !cfg!(target_os = "macos") {
        return false;
    }
    std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "sysctl.proc_translated"])
        .output()
        .ok()
        .is_some_and(|o| translated_from(&String::from_utf8_lossy(&o.stdout)))
}

/// The answer of `sysctl -n sysctl.proc_translated` ("1" when translated; "0" or an error, with
/// nothing on stdout, when native).
pub fn translated_from(sysctl: &str) -> bool {
    sysctl.trim() == "1"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rosetta_is_known_from_the_sysctl_answer() {
        assert!(translated_from("1\n"));
        assert!(!translated_from("0\n"));
        assert!(!translated_from(""));
    }

    #[test]
    fn graphics_are_read_from_the_profiler_and_the_chip_family() {
        let m5 = "Graphics/Displays:\n\n    Apple M5 Pro:\n\n      Chipset Model: Apple M5 Pro\n      Type: GPU\n";
        let g = graphics_from("aarch64", m5);
        assert_eq!(g.gpu, "Apple M5 Pro");
        assert!(g.apple_silicon);
        let amd = "    AMD Radeon Pro 5500M:\n\n      Chipset Model: AMD Radeon Pro 5500M\n";
        let g = graphics_from("x86_64", amd);
        assert_eq!(g.gpu, "AMD Radeon Pro 5500M");
        assert!(!g.apple_silicon);
        // an Intel build under Rosetta on an Apple chip is still an Apple chip
        assert!(graphics_from("x86_64", m5).apple_silicon);
        assert_eq!(graphics_from("x86_64", "").gpu, "");
    }

    #[test]
    fn this_computer_reports_something_sensible() {
        let m = SysMachine.info();
        assert!(m.cpu_cores >= 1);
        assert!(m.ram_gb > 0.25, "{m:?}");
        assert!(!m.cpu_name.is_empty() && !m.os.is_empty());
    }
}
