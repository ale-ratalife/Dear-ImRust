//! Metrics and debug information

/// Debug metrics
#[derive(Debug, Clone, Default)]
pub struct DebugMetrics {
    pub render_vertices: i32,
    pub render_indices: i32,
    pub render_cmdlists: i32,
    pub active_windows: i32,
    pub active_drawlists: i32,
    pub hover_time: f32,
    pub hover_id: u32,
    pub active_id: u32,
    pub focus_id: u32,
    pub focus_window: u32,
    pub frame_count: i32,
    pub frame_time: f32,
    pub cpu_time: f32,
    pub gpu_time: f32,
}

impl DebugMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn add_draw_list(&mut self, vertices: i32, indices: i32, cmdlists: i32) {
        self.render_vertices += vertices;
        self.render_indices += indices;
        self.render_cmdlists += cmdlists;
        self.active_drawlists += 1;
    }
}

/// Performance metrics
#[derive(Debug, Clone, Default)]
pub struct PerfMetrics {
    pub frame_times: [f32; 120],
    pub frame_count: usize,
    pub avg_frame_time: f32,
    pub min_frame_time: f32,
    pub max_frame_time: f32,
}

impl PerfMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_frame_time(&mut self, dt: f32) {
        let idx = self.frame_count % 120;
        self.frame_times[idx] = dt;
        self.frame_count += 1;

        let count = self.frame_count.min(120);
        let sum: f32 = self.frame_times[..count].iter().sum();
        self.avg_frame_time = sum / count as f32;
        self.min_frame_time = self.frame_times[..count].iter().copied().fold(f32::INFINITY, f32::min);
        self.max_frame_time = self.frame_times[..count].iter().copied().fold(f32::NEG_INFINITY, f32::max);
    }
}