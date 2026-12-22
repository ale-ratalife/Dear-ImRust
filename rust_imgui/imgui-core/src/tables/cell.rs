//! Table cell implementation

/// Table cell builder
#[derive(Debug)]
pub struct TableCellBuilder<'a> {
    pub ui: &'a mut crate::core::Ui<'a>,
    pub column: i32,
}

impl<'a> TableCellBuilder<'a> {
    pub fn new(ui: &'a mut crate::core::Ui<'a>, column: i32) -> Self {
        Self { ui, column }
    }
}