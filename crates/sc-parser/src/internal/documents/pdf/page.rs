#![allow(dead_code)]
//! PDF 页树：遍历 `/Pages`、继承 `/Resources` 与 `/MediaBox`、防环与页数闸门。

use std::collections::BTreeSet;

use super::object::{PdfDict, PdfDocument, PdfError, PdfValue, dict_int, dict_name};

/// 单页信息。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Page {
    /// 1 起的页号。
    pub(crate) number: usize,
    /// `/MediaBox`，缺省 `[0, 0, 612, 792]`。
    pub(crate) media_box: [i64; 4],
    /// 解析后的 `/Resources` 字典（继承结果）。
    pub(crate) resources: Option<PdfDict>,
    /// `/Contents`（引用或数组元素，按原样保留）。
    pub(crate) contents: Vec<PdfValue>,
}

/// 遍历页树；实际页数为准，`/Count` 只用于提前拒绝。
pub(crate) fn collect(document: &PdfDocument, max_pages: usize) -> Result<Vec<Page>, PdfError> {
    let root = match document.trailer.get("Root") {
        Some(PdfValue::Reference(number, generation)) => (*number, *generation),
        _ => return Err(PdfError::Corrupt),
    };
    let catalog = match document.object(root.0, root.1) {
        Some(PdfValue::Dict(dict)) => dict,
        _ => return Err(PdfError::Corrupt),
    };
    let pages_reference = match catalog.get("Pages") {
        Some(PdfValue::Reference(number, generation)) => (*number, *generation),
        _ => return Err(PdfError::Corrupt),
    };
    let mut visited = BTreeSet::new();
    let mut pages = Vec::new();
    walk(
        document,
        pages_reference,
        None,
        None,
        &mut visited,
        &mut pages,
        max_pages,
    )?;
    if pages.is_empty() {
        return Err(PdfError::Corrupt);
    }
    Ok(pages)
}

fn walk(
    document: &PdfDocument,
    node: (u32, u16),
    inherited_resources: Option<PdfDict>,
    inherited_box: Option<[i64; 4]>,
    visited: &mut BTreeSet<(u32, u16)>,
    pages: &mut Vec<Page>,
    max_pages: usize,
) -> Result<(), PdfError> {
    if !visited.insert(node) {
        return Ok(());
    }
    let dict = match document.object(node.0, node.1) {
        Some(PdfValue::Dict(dict)) => dict,
        _ => return Err(PdfError::Corrupt),
    };
    let resources = match dict.get("Resources") {
        Some(value) => match document.resolve(value) {
            Some(PdfValue::Dict(resources)) => Some(resources.clone()),
            _ => inherited_resources,
        },
        None => inherited_resources,
    };
    let media_box = media_box(dict)
        .or(inherited_box)
        .unwrap_or([0, 0, 612, 792]);

    if dict_name(dict, "Type") == Some("Pages") || dict.contains_key("Kids") {
        if let Some(count) = dict_int(dict, "Count")
            && count > max_pages as i64
        {
            return Err(PdfError::TooLarge);
        }
        let kids = match dict.get("Kids") {
            Some(PdfValue::Array(items)) => items.clone(),
            _ => return Err(PdfError::Corrupt),
        };
        for kid in kids {
            let (number, generation) = match kid {
                PdfValue::Reference(number, generation) => (number, generation),
                _ => continue,
            };
            walk(
                document,
                (number, generation),
                resources.clone(),
                Some(media_box),
                visited,
                pages,
                max_pages,
            )?;
        }
        return Ok(());
    }

    if dict_name(dict, "Type") != Some("Page") && !dict.contains_key("Contents") {
        return Ok(());
    }
    if pages.len() >= max_pages {
        return Err(PdfError::TooLarge);
    }
    let contents = match dict.get("Contents") {
        Some(PdfValue::Array(items)) => items.clone(),
        Some(value) => vec![value.clone()],
        None => Vec::new(),
    };
    pages.push(Page {
        number: pages.len() + 1,
        media_box,
        resources,
        contents,
    });
    Ok(())
}

fn media_box(dict: &PdfDict) -> Option<[i64; 4]> {
    let items = match dict.get("MediaBox")? {
        PdfValue::Array(items) => items,
        _ => return None,
    };
    if items.len() < 4 {
        return None;
    }
    let mut values = [0i64; 4];
    for (index, item) in items.iter().take(4).enumerate() {
        values[index] = match item {
            PdfValue::Integer(value) => *value,
            PdfValue::Real(value) => *value as i64,
            _ => return None,
        };
    }
    Some(values)
}
