// SPDX-License-Identifier: MIT
//! Worksheet access for the native editor. Never upload an XLSX package for a cell edit.
use crate::transport::field;
use crate::{Document, Error, Result};
use serde_json::{json, Value};
use std::sync::Arc;

#[derive(Clone)]
pub struct Workbook(Arc<Book>);
struct Book {
    doc: Document,
    session: String,
    sheets: Vec<Sheet>,
}
#[derive(Clone)]
pub struct Sheet {
    id: String,
    name: String,
}
impl Sheet {
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Cell {
    address: String,
    value: Value,
    formula: Value,
    kind: String,
    display: String,
}
impl Cell {
    pub fn address(&self) -> &str {
        &self.address
    }
    pub fn display(&self) -> &str {
        &self.display
    }
    pub fn editable(&self) -> bool {
        if self.formula.as_str().is_some_and(|s| s.starts_with('=')) {
            return false;
        }
        match self.kind.as_str() {
            "String" => self.value.is_string(),
            "Integer" | "Double" => self.value.is_number(),
            "Empty" => self.value.is_null() || self.value == "",
            _ => false,
        }
    }
    /// Typed constants only. A formula must never be treated as its cached value.
    pub fn constant(&self) -> Option<Value> {
        if self.formula.as_str().is_some_and(|s| s.starts_with('=')) {
            return None;
        }
        match self.kind.as_str() {
            "Boolean" if self.value.is_boolean() => Some(self.value.clone()),
            "Empty" if self.editable() => Some(Value::Null),
            _ if self.editable() => Some(self.value.clone()),
            _ => None,
        }
    }
    pub fn raw(&self) -> String {
        match &self.value {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            v => v.to_string(),
        }
    }
    fn parse(&self, input: &str) -> Result<Value> {
        if !self.editable()
            || input.trim().is_empty()
            || input.len() > 1024
            || input.chars().any(char::is_control)
        {
            return Err(Error::Value);
        }
        if self.kind != "String" {
            if let Ok(n) = input.parse::<f64>() {
                if !n.is_finite() || input.bytes().filter(u8::is_ascii_digit).count() > 15 {
                    return Err(Error::Value);
                }
                return Ok(json!(n));
            }
            if self.kind != "Empty" {
                return Err(Error::Value);
            }
        }
        // Never allow a literal update to introduce a formula or an external link formula.
        if input.trim_start().starts_with(['=', '+', '-', '@']) {
            return Err(Error::Value);
        }
        Ok(Value::String(input.to_owned()))
    }
}

pub struct Grid {
    book: Workbook,
    sheet: usize,
    anchor: String,
    rows: Vec<Vec<Cell>>,
}
impl Grid {
    #[cfg(test)]
    pub(crate) fn connection(&self) -> &Workbook {
        &self.book
    }
    pub fn rows(&self) -> &[Vec<Cell>] {
        &self.rows
    }
    pub fn sheet(&self) -> usize {
        self.sheet
    }
    pub fn anchor(&self) -> &str {
        &self.anchor
    }
    pub fn edit(&self, address: &str, input: &str) -> Result<Edit> {
        let target = self
            .rows
            .iter()
            .flatten()
            .find(|c| c.address == address)
            .ok_or(Error::Address)?;
        let value = target.parse(input)?;
        if same(&target.value, &value) {
            return Err(Error::Value);
        }
        Ok(Edit {
            book: self.book.clone(),
            sheet: self.sheet,
            before: target.clone(),
            value,
            anchor: self.anchor.clone(),
        })
    }
}

/// A command is bound to the exact workbook session, worksheet ID and displayed cell.
pub struct Edit {
    book: Workbook,
    sheet: usize,
    before: Cell,
    value: Value,
    anchor: String,
}
fn same(a: &Value, b: &Value) -> bool {
    a == b || matches!((a.as_f64(),b.as_f64()),(Some(x),Some(y)) if x==y)
}
impl Edit {
    /// Graph has no per-cell compare-and-swap. Check immediately before and after a single PATCH.
    /// A transport error after dispatch can mean success. Never retry a write automatically.
    pub fn publish(self) -> Result<Grid> {
        let b = &self.book;
        let address = &self.before.address;
        let fresh = b.read(self.sheet, &self.anchor)?;
        let current = fresh
            .rows
            .iter()
            .flatten()
            .find(|c| c.address() == address)
            .ok_or(Error::Changed)?;
        if current != &self.before {
            return Err(Error::Changed);
        }
        self.send()
    }
    fn send(self) -> Result<Grid> {
        let b = &self.book;
        let address = &self.before.address;
        let path = b.range(self.sheet, address)?;
        if let Err(e) = b.0.doc.client.request(
            "PATCH",
            &path,
            Some(&b.0.session),
            Some(json!({"values":[[self.value]]})),
        ) {
            return Err(match e {
                Error::Busy(_)
                | Error::Locked
                | Error::Permission
                | Error::Changed
                | Error::Expired
                | Error::Missing => e,
                _ => Error::Unconfirmed,
            });
        }
        let after = b
            .read(self.sheet, &self.anchor)
            .map_err(|_| Error::Unconfirmed)?;
        if !after
            .rows
            .iter()
            .flatten()
            .any(|c| c.address() == address && c.constant().is_some_and(|v| same(&v, &self.value)))
        {
            return Err(Error::Unconfirmed);
        }
        Ok(after)
    }
}

fn close(doc: Document, session: String) {
    let _ = std::thread::Builder::new()
        .name("nodalia-close-book".into())
        .spawn(move || {
            let _ = doc.client.request(
                "POST",
                &format!("{}/workbook/closeSession", doc.path),
                Some(&session),
                None,
            );
        });
}
impl Drop for Book {
    fn drop(&mut self) {
        if !self.session.is_empty() {
            close(self.doc.clone(), std::mem::take(&mut self.session))
        }
    }
}

impl Document {
    pub fn workbook(&self) -> Result<Workbook> {
        if !self.supports_workbook() {
            return Err(Error::Unsupported);
        }
        let v = self.client.request(
            "POST",
            &format!("{}/workbook/createSession", self.path),
            None,
            Some(json!({"persistChanges":true})),
        )?;
        let mut book = Book {
            doc: self.clone(),
            session: field(&v, "id")?.to_owned(),
            sheets: vec![],
        };
        let sheets = self.client.request(
            "GET",
            &format!("{}/workbook/worksheets", self.path),
            Some(&book.session),
            None,
        )?;
        for row in sheets["value"].as_array().ok_or(Error::Invalid)? {
            if !field(row, "visibility")?.eq_ignore_ascii_case("visible") {
                continue;
            }
            let raw = field(row, "id")?;
            if !raw
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_{}".contains(&c))
            {
                return Err(Error::Invalid);
            }
            let id = raw.replace('{', "%7B").replace('}', "%7D");
            book.sheets.push(Sheet {
                id,
                name: field(row, "name")?.into(),
            });
        }
        if book.sheets.is_empty() {
            return Err(Error::Unsupported);
        }
        Ok(Workbook(Arc::new(book)))
    }
}

pub(crate) fn point(a: &str) -> Result<(u32, u32)> {
    let s = a.trim().to_ascii_uppercase();
    let n = s.bytes().take_while(u8::is_ascii_uppercase).count();
    let digits = &s[n..];
    if !(1..=3).contains(&n)
        || digits.len() > 7
        || digits.starts_with('0')
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(Error::Address);
    }
    let col = s[..n]
        .bytes()
        .fold(0u32, |acc, b| 26 * acc + u32::from(b - b'A' + 1));
    let row = digits.parse::<u32>().map_err(|_| Error::Address)?;
    if col > 16384 || !(1..=1048576).contains(&row) {
        return Err(Error::Address);
    }
    Ok((col, row))
}
fn label(mut col: u32, row: u32) -> String {
    let mut name = String::new();
    while col > 0 {
        col -= 1;
        name.insert(0, (b'A' + (col % 26) as u8) as char);
        col /= 26
    }
    format!("{name}{row}")
}
impl Workbook {
    pub fn sheets(&self) -> &[Sheet] {
        &self.0.sheets
    }
    fn range(&self, sheet: usize, a: &str) -> Result<String> {
        let id = &self.sheets().get(sheet).ok_or(Error::Address)?.id;
        Ok(format!(
            "{}/workbook/worksheets/{id}/range(address='{a}')",
            self.0.doc.path
        ))
    }
    pub fn read(&self, sheet: usize, anchor: &str) -> Result<Grid> {
        self.area(sheet, anchor, 6, 12)
    }
    /// Read a block near a selection anywhere on a visible sheet.
    pub fn window(&self, sheet: usize, anchor: &str) -> Result<Grid> {
        self.area(sheet, anchor, 20, 40)
    }

    /// Check every literal in a local edit before publishing its first cell.
    pub fn accepts(value: &Value) -> bool {
        match value {
            Value::String(s) => {
                !s.trim().is_empty()
                    && s.len() <= 1024
                    && !s.trim_start().starts_with(['=', '+', '-', '@'])
                    && !s.chars().any(char::is_control)
            }
            Value::Number(n) => n.to_string().bytes().filter(u8::is_ascii_digit).count() <= 15,
            Value::Bool(_) => true,
            _ => false,
        }
    }

    /// The caller passes the value in the document it actually opened. Never infer
    /// that value from the latest Graph response, as a second editor may already have saved.
    pub fn write_constant(
        &self,
        sheet: usize,
        address: &str,
        expected: &Value,
        value: &Value,
    ) -> Result<()> {
        if !Self::accepts(value) {
            return Err(Error::Value);
        }
        let current = self.area(sheet, address, 1, 1)?;
        let cell = current
            .rows
            .first()
            .and_then(|row| row.first())
            .ok_or(Error::Invalid)?;
        let actual = cell.constant().ok_or(Error::Changed)?;
        if !same(&actual, expected) {
            return Err(Error::Changed);
        }
        if same(&actual, value) {
            return Ok(());
        }
        Edit {
            book: self.clone(),
            sheet,
            before: cell.clone(),
            value: value.clone(),
            anchor: current.anchor.clone(),
        }
        .send()?;
        Ok(())
    }

    fn area(&self, sheet: usize, anchor: &str, cols: u32, rows_count: u32) -> Result<Grid> {
        let (left, top) = point(anchor)?;
        let right = (left + cols - 1).min(16384);
        let bottom = (top + rows_count - 1).min(1048576);
        let anchor = label(left, top);
        let area = format!("{anchor}:{}", label(right, bottom));
        let res = self.0.doc.client.request(
            "GET",
            &self.range(sheet, &area)?,
            Some(&self.0.session),
            None,
        )?;
        if res["rowIndex"] != top - 1
            || res["columnIndex"] != left - 1
            || res["rowCount"] != bottom - top + 1
            || res["columnCount"] != right - left + 1
        {
            return Err(Error::Invalid);
        }
        let mut rows = vec![];
        for r in top..=bottom {
            let mut cells = vec![];
            for c in left..=right {
                let get = |k: &str| {
                    res[k]
                        .get((r - top) as usize)
                        .and_then(|v| v.get((c - left) as usize))
                        .ok_or(Error::Invalid)
                };
                cells.push(Cell {
                    address: label(c, r),
                    value: get("values")?.clone(),
                    formula: get("formulas")?.clone(),
                    kind: get("valueTypes")?.as_str().ok_or(Error::Invalid)?.into(),
                    display: get("text")?.as_str().ok_or(Error::Invalid)?.into(),
                });
            }
            rows.push(cells);
        }
        Ok(Grid {
            book: self.clone(),
            sheet,
            anchor,
            rows,
        })
    }
}
