#![allow(dead_code)]
//! Markdown HTML 片段剥离：脚本/样式等整段丢弃，其余标签剥离保留文本。
//!
//! 不经 DOM；只做字符级剥离与命名/数字实体解码，不执行任何脚本。

/// 剥离结果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Fragment {
    /// 保留文本。
    pub(crate) text: String,
    /// 是否丢弃过 script/style/iframe/object/embed。
    pub(crate) removed_active: bool,
}

/// 剥离 HTML 片段。
pub(crate) fn strip(input: &str) -> Fragment {
    let mut result = Fragment::default();
    let mut rest = input;
    while let Some(start) = rest.find('<') {
        result.text.push_str(&rest[..start]);
        rest = &rest[start..];
        let lower = rest.to_ascii_lowercase();
        let active = ["script", "style", "iframe", "object", "embed"]
            .iter()
            .find(|tag| {
                lower.starts_with(&format!("<{tag}")) || lower.starts_with(&format!("</{tag}"))
            });
        if let Some(tag) = active {
            result.removed_active = true;
            let close = format!("</{tag}>");
            if let Some(end) = lower.find(&close) {
                rest = &rest[end + close.len()..];
                continue;
            }
            return result;
        }
        if let Some(end) = rest.find('>') {
            rest = &rest[end + 1..];
        } else {
            break;
        }
    }
    result.text.push_str(rest);
    result.text = decode_entities(&result.text);
    result
}

fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find('&') {
        out.push_str(&rest[..position]);
        rest = &rest[position..];
        let Some(end) = rest.find(';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(character) = decoded {
            out.push(character);
            rest = &rest[end + 1..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}
