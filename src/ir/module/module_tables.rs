//! Intermediate representation of the Tables in a Module

use crate::error::Error::{InvalidOperation, UnknownId};
use crate::ir::id::TableID;
use crate::ir::types;
use crate::ir::types::{ElementItems, ElementKind, InjectTag, Tag, TagUtils};
use wasmparser::{RefType, TableType};

/// Tables Section of a module
#[derive(Clone, Debug, Default)]
pub struct ModuleTables<'a> {
    tables: Vec<Table<'a>>,
}

impl<'a> ModuleTables<'a> {
    /// Create a new table section
    pub fn new(tables: Vec<Table<'a>>) -> Self {
        ModuleTables { tables }
    }

    /// Check if there are any tables
    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// Create an iterable over the table section
    pub fn iter(&self) -> std::slice::Iter<'_, Table<'_>> {
        self.tables.iter()
    }

    /// Finds a unique function table in a module.
    ///
    /// Modules produced by compilers like LLVM typically have one function
    /// table for indirect function calls. This function will look for a single
    /// function table inside this module, and return that if found. If no
    /// function tables are present `None` will be returned
    ///
    /// # Errors
    ///
    /// Returns an error if there are two function tables in this module
    ///
    /// Inspired from [walrus' implementation]
    ///
    /// [walrus' implementation]: https://docs.rs/walrus/latest/walrus/struct.ModuleTables.html#method.main_function_table
    pub fn main_function(&self) -> types::Result<Option<TableID>> {
        let mut tables = self
            .tables
            .iter()
            .enumerate()
            .filter(|(_, t)| t.ty.element_type == RefType::FUNCREF);
        let id = tables.next().map(|(index, _)| TableID(index as u32));
        if tables.next().is_some() {
            return Err(InvalidOperation(
                "module contains more than one function table".to_string(),
            ));
        }
        Ok(id)
    }

    /// Get a table
    pub fn get(&self, table_id: TableID) -> Option<TableType> {
        if *table_id < self.tables.len() as u32 {
            return Some(self.tables[*table_id as usize].ty);
        }
        None
    }

    /// Get a mutable reference to a table
    pub fn get_mut(&mut self, table_id: TableID) -> types::Result<&mut TableType> {
        if *table_id < self.tables.len() as u32 {
            return Ok(&mut self.tables[*table_id as usize].ty);
        }
        Err(UnknownId("Invalid Table ID".to_string()))
    }
}

#[derive(Clone, Debug)]
pub struct Table<'a> {
    pub ty: TableType,
    pub init_expr: Option<wasmparser::ConstExpr<'a>>,
    tag: InjectTag,
}
impl TagUtils for Table<'_> {
    fn get_or_create_tag(&mut self) -> &mut Tag {
        self.tag.get_or_insert_default()
    }

    fn get_tag(&self) -> &Option<Tag> {
        &self.tag
    }
}
impl<'a> Table<'a> {
    pub fn new(
        ty: TableType,
        init_expr: Option<wasmparser::ConstExpr<'a>>,
        tag: InjectTag,
    ) -> Self {
        Self { ty, init_expr, tag }
    }
}

#[derive(Clone, Debug)]
pub struct Element<'a> {
    pub kind: ElementKind<'a>,
    pub items: ElementItems<'a>,
    tag: InjectTag,
}

impl TagUtils for Element<'_> {
    fn get_or_create_tag(&mut self) -> &mut Tag {
        self.tag.get_or_insert_default()
    }

    fn get_tag(&self) -> &Option<Tag> {
        &self.tag
    }
}

impl<'a> Element<'a> {
    pub fn new(kind: ElementKind<'a>, items: ElementItems<'a>, tag: InjectTag) -> Self {
        Self { kind, items, tag }
    }
}
