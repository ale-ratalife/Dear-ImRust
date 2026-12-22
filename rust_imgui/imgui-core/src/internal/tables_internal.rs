//! Internal table operations

use crate::tables::{Table, TableFlags, TableColumn, TableColumnFlags};

/// Internal table manager
#[derive(Debug, Clone, Default)]
pub struct TablesInternal {
    pub tables: Vec<Table>,
    pub current_table: Option<usize>,
    pub last_outer_rect: crate::math::Rect,
}

impl TablesInternal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_table(&mut self, id: u32, columns: i32, flags: TableFlags) -> Option<&mut Table> {
        let table = Table::new(id, columns, flags);
        self.tables.push(table);
        self.current_table = Some(self.tables.len() - 1);
        self.tables.last_mut()
    }

    pub fn end_table(&mut self) {
        self.current_table = None;
    }

    pub fn get_current_table(&mut self) -> Option<&mut Table> {
        self.current_table.and_then(|i| self.tables.get_mut(i))
    }
}