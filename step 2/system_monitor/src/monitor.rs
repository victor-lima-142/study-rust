use sysinfo::{Components, System};

pub struct SystemData {
    pub cpu_temp: Vec<(String, f32)>,
    pub total_memory: f64,
    pub used_memory: f64,
    pub memory_percent: f64,
    pub total_swap: f64,
    pub used_swap: f64,
    pub process_count: usize,
}

pub struct SystemMonitor {
    sys: System,
    components: Components,
}

impl SystemMonitor {
    pub fn new() -> Self {
        Self {
            sys: System::new_all(),
            components: Components::new_with_refreshed_list(),
        }
    }

    pub fn refresh_data(&mut self) -> SystemData {
        self.sys.refresh_all();
        self.components.refresh();

        let cpu_temp = self.collect_temperatures();
        let (total_memory, used_memory) = self.get_memory_info();
        let (total_swap, used_swap) = self.get_swap_info();
        let process_count = self.sys.processes().len();

        SystemData {
            cpu_temp,
            total_memory,
            used_memory,
            memory_percent: (used_memory / total_memory) * 100.0,
            total_swap,
            used_swap,
            process_count,
        }
    }

    fn collect_temperatures(&self) -> Vec<(String, f32)> {
        self.components
            .iter()
            .filter(|c| {
                let label = c.label();
                label.contains("CPU") || label.contains("Core") || label.contains("Tctl")
            })
            .map(|c| (c.label().to_string(), c.temperature()))
            .collect()
    }

    fn get_memory_info(&self) -> (f64, f64) {
        let total = self.sys.total_memory() as f64 / 1_073_741_824.0;
        let used = self.sys.used_memory() as f64 / 1_073_741_824.0;
        (total, used)
    }

    fn get_swap_info(&self) -> (f64, f64) {
        let total = self.sys.total_swap() as f64 / 1_073_741_824.0;
        let used = self.sys.used_swap() as f64 / 1_073_741_824.0;
        (total, used)
    }
}