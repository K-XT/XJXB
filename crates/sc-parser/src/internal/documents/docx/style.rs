#![allow(dead_code)]
//! DOCX 样式：标题层级与列表有序性；优先级 样式名 > outlineLvl > ilvl。

use std::collections::{BTreeMap, BTreeSet};

use super::xml::Node;

/// 解析后的样式表。
#[derive(Debug, Clone, Default)]
pub(crate) struct Styles {
    names: BTreeMap<String, String>,
    outline: BTreeMap<String, u8>,
    ordered: BTreeMap<String, bool>,
    numbered: BTreeSet<String>,
}

impl Styles {
    /// 解析 `styles.xml` 与 `numbering.xml`。
    pub(crate) fn parse(styles: Option<&Node>, numbering: Option<&Node>) -> Styles {
        let mut result = Styles::default();
        if let Some(root) = styles {
            for style in descendants(root, "style") {
                let Some(style_id) = style.attr("styleId") else {
                    continue;
                };
                if let Some(name) = style.child("name").and_then(|node| node.attr("val")) {
                    result.names.insert(style_id.to_owned(), name.to_owned());
                }
                if let Some(level) = style
                    .child("pPr")
                    .and_then(|p| p.child("outlineLvl"))
                    .and_then(|lvl| lvl.attr("val"))
                    .and_then(|value| value.parse::<u8>().ok())
                {
                    result.outline.insert(style_id.to_owned(), level);
                }
                if style.child("pPr").and_then(|p| p.child("numPr")).is_some() {
                    result.numbered.insert(style_id.to_owned());
                }
            }
        }
        if let Some(root) = numbering {
            for level in descendants(root, "lvl") {
                let Some(ilvl) = level.attr("ilvl") else {
                    continue;
                };
                let ordered = level
                    .child("numFmt")
                    .and_then(|fmt| fmt.attr("val"))
                    .is_some_and(|value| value != "bullet");
                result.ordered.insert(ilvl.to_owned(), ordered);
            }
        }
        result
    }

    /// 标题层级；`None` 表示普通段落（不猜加粗大字）。
    pub(crate) fn heading(&self, style_id: Option<&str>, ilvl: Option<u8>) -> Option<u8> {
        if let Some(style_id) = style_id {
            if let Some(name) = self.names.get(style_id)
                && let Some(level) = parse_heading_name(name)
            {
                return Some(level.clamp(1, 6));
            }
            if let Some(level) = self.outline.get(style_id) {
                return Some((level + 1).clamp(1, 6));
            }
            if self.numbered.contains(style_id)
                && let Some(ilvl) = ilvl
            {
                return Some((ilvl + 1).clamp(1, 6));
            }
        }
        if let Some(ilvl) = ilvl {
            return Some((ilvl + 1).clamp(1, 6));
        }
        None
    }

    /// 列表是否有序。
    pub(crate) fn ordered(&self, ilvl: Option<u8>) -> bool {
        ilvl.and_then(|value| self.ordered.get(&value.to_string()).copied())
            .unwrap_or(false)
    }
}

fn parse_heading_name(name: &str) -> Option<u8> {
    let lower = name.trim().to_ascii_lowercase();
    if lower == "title" {
        return Some(1);
    }
    for prefix in ["Heading 1", "heading 1", "标题 1"] {
        if lower.starts_with(&prefix.to_ascii_lowercase()) {
            let suffix = name
                .trim()
                .chars()
                .last()
                .and_then(|character| character.to_digit(10));
            return suffix.map(|value| value as u8);
        }
    }
    parse_trailing_level(name)
}

fn parse_trailing_level(name: &str) -> Option<u8> {
    let digits: String = name
        .trim()
        .chars()
        .rev()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        return None;
    }
    digits.chars().rev().collect::<String>().parse::<u8>().ok()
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
