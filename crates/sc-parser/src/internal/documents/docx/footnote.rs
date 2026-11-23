#![allow(dead_code)]
//! DOCX 脚注：`footnotes.xml`/`endnotes.xml`，跳过 separator/continuationSeparator。

use std::collections::BTreeMap;

use super::xml::Node;

/// 解析脚注定义（id → 文本）。
pub(crate) fn definitions(root: &Node) -> BTreeMap<u32, String> {
    let mut map = BTreeMap::new();
    for footnote in descendants(root, "footnote")
        .into_iter()
        .chain(descendants(root, "endnote"))
    {
        let Some(id) = footnote.attr("id") else {
            continue;
        };
        if id == "-1" || id == "0" || id == "separator" || id == "continuationSeparator" {
            continue;
        }
        let Ok(id) = id.parse::<u32>() else {
            continue;
        };
        map.insert(id, footnote.deep_text());
    }
    map
}

fn descendants<'a>(node: &'a Node, name: &str) -> Vec<&'a Node> {
    let mut out = Vec::new();
    for child in &node.children {
        if child.name == name {
            out.push(child);
        }
        out.extend(descendants(child, name));
    }
    out
}
