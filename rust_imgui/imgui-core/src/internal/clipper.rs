//! List clipper for efficient rendering of large lists

/// List clipper
#[derive(Debug, Clone)]
pub struct ListClipper {
    pub items_count: i32,
    pub step_no: i32,
    pub display_start: i32,
    pub display_end: i32,
    pub items_height: f32,
    pub start_pos_y: f32,
    pub temp_data: Vec<f32>,
}

impl ListClipper {
    /// Create a new list clipper
    pub fn new(items_count: i32, items_height: f32) -> Self {
        Self {
            items_count,
            step_no: 0,
            display_start: 0,
            display_end: 0,
            items_height,
            start_pos_y: 0.0,
            temp_data: Vec::new(),
        }
    }

    /// Begin clipping
    pub fn begin(&mut self, items_count: i32, items_height: f32) {
        self.items_count = items_count;
        self.items_height = items_height;
        self.step_no = 0;
        self.display_start = 0;
        self.display_end = 0;
    }

    /// Step through the clipper
    pub fn step(&mut self) -> bool {
        match self.step_no {
            0 => {
                self.step_no = 1;
                self.display_start = 0;
                self.display_end = self.items_count;
                true
            }
            _ => false,
        }
    }

    /// End clipping
    pub fn end(&mut self) {
        self.step_no = -1;
    }

    /// Get display start index
    pub fn display_start(&self) -> i32 {
        self.display_start
    }

    /// Get display end index
    pub fn display_end(&self) -> i32 {
        self.display_end
    }
}