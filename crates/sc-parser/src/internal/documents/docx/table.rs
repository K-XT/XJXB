#![allow(dead_code)]
//! DOCX 表格：`w:tr` → TableRow；`gridSpan` 不展开、`vMerge continue` 空串。

use super::xml::Node;

/// 表格单元格上限。
pub(crate) const MAX_CELLS: usize = 64;
/// 单元格文本上限 4096。
pub(crate) const MAX_CELL_CHARS: usize = 4096;

/// 解析表格为行/单元格序列。
pub(crate) fn rows(table: &Node) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for row in table.children.iter().filter(|node| node.name == "tr") {
        let mut cells = Vec::new();
        for cell in row.children.iter().filter(|node| node.name == "tc") {
            if cells.len() >= MAX_CELLS {
                break;
            }
            let merged = cell
                .child("tcPr")
                .and_then(|properties| properties.child("vMerge"))
                .and_then(|merge| merge.attr("type"))
                .is_some_and(|value| value == "continue");
            let text = if merged {
                String::new()
            } else {
                cell.deep_text()
                    .chars()
                    .take(MAX_CELL_CHARS)
                    .collect::<String>()
            };
            cells.push(text);
        }
        rows.push(cells);
    }
    rows
}
