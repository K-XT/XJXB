#![allow(dead_code)]
//! OOXML 事件层：全 crate 唯一的第三方 XML 解析点。
//!
//! 只保留本地名与必要属性；构建自有树，其它 DOCX 模块不接触第三方 XML 库。

use std::collections::BTreeMap;

use quick_xml::{
    Reader,
    events::{BytesStart, Event as XmlEvent},
};

/// XML 错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XmlError {
    /// 结构损坏。
    Corrupt,
    /// 非法 UTF-8/实体。
    Invalid,
    /// 嵌套超过 256。
    TooDeep,
}

/// 自有 XML 节点。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Node {
    /// 本地名。
    pub(crate) name: String,
    /// 必要属性（本地名 → 值）。
    pub(crate) attrs: BTreeMap<String, String>,
    /// 直接文本。
    pub(crate) text: String,
    /// 子节点（文档序）。
    pub(crate) children: Vec<Node>,
}

impl Node {
    /// 按本地名查找第一个直接子节点。
    pub(crate) fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|child| child.name == name)
    }

    /// 属性值。
    pub(crate) fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }

    /// 先序遍历文本拼接。
    pub(crate) fn deep_text(&self) -> String {
        let mut text = self.text.clone();
        for child in &self.children {
            text.push_str(&child.deep_text());
        }
        text
    }
}

/// 解析 XML 为自有树；深度上限 256。
pub(crate) fn parse(bytes: &[u8]) -> Result<Node, XmlError> {
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(false);
    let mut root = Node::default();
    let mut stack: Vec<Node> = Vec::new();
    let mut depth = 0usize;

    loop {
        match reader.read_event() {
            Ok(XmlEvent::Start(start)) => {
                depth += 1;
                if depth > 256 {
                    return Err(XmlError::TooDeep);
                }
                stack.push(node_of(&start)?);
            }
            Ok(XmlEvent::Empty(empty)) => {
                let node = node_of(&empty)?;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    root.children.push(node);
                }
            }
            Ok(XmlEvent::End(_)) => {
                let Some(node) = stack.pop() else {
                    return Err(XmlError::Corrupt);
                };
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    root.children.push(node);
                }
                depth = depth.saturating_sub(1);
            }
            Ok(XmlEvent::Text(text)) => {
                let value = text.unescape().map_err(|_| XmlError::Invalid)?;
                if let Some(parent) = stack.last_mut() {
                    parent.text.push_str(&value);
                } else {
                    root.text.push_str(&value);
                }
            }
            Ok(XmlEvent::Eof) => break,
            Ok(_) => {}
            Err(_) => return Err(XmlError::Corrupt),
        }
    }
    if !stack.is_empty() {
        return Err(XmlError::Corrupt);
    }
    Ok(root)
}

fn node_of(start: &BytesStart<'_>) -> Result<Node, XmlError> {
    let name =
        String::from_utf8(start.local_name().as_ref().to_vec()).map_err(|_| XmlError::Invalid)?;
    let mut attrs = BTreeMap::new();
    for attribute in start.attributes().with_checks(false) {
        let attribute = attribute.map_err(|_| XmlError::Corrupt)?;
        let key = String::from_utf8(attribute.key.local_name().as_ref().to_vec())
            .map_err(|_| XmlError::Invalid)?;
        let value = attribute
            .unescape_value()
            .map_err(|_| XmlError::Invalid)?
            .to_string();
        attrs.insert(key, value);
    }
    Ok(Node {
        name,
        attrs,
        text: String::new(),
        children: Vec::new(),
    })
}
