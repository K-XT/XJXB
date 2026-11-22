#![allow(dead_code)]
//! 区域剥离：8 阶段固定顺序 + 登录墙判定；每阶段最多产出一条登记原因。

use crate::api::StripReason;
use crate::internal::dom::Dom;
use crate::rules::{
    AUTHOR_BIO_TEXT_MAX, COMMENT_TEXT_MAX, REGION_EXEMPTIONS, REGION_WORDS, STRIP_PATH_MAX,
};

/// 剥离判定输入（已提取的形态，不含业务字段）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StripNode {
    pub(crate) tag: String,
    pub(crate) words: Vec<String>,
    pub(crate) text: String,
    pub(crate) text_chars: usize,
    pub(crate) link_chars: usize,
    pub(crate) hidden: bool,
    pub(crate) style_hidden: bool,
    pub(crate) aria_hidden: bool,
    pub(crate) is_root: bool,
    pub(crate) sibling_count: usize,
    pub(crate) role: Option<String>,
    pub(crate) itemprop: Option<String>,
    pub(crate) data_ad: bool,
    pub(crate) has_author_time: bool,
    pub(crate) has_heading: bool,
    pub(crate) in_article: bool,
    pub(crate) in_main: bool,
}

impl StripNode {
    pub(crate) fn new(tag: &str, class: &str) -> StripNode {
        StripNode {
            tag: tag.to_owned(),
            words: split_words(class),
            text: String::new(),
            text_chars: 0,
            link_chars: 0,
            hidden: false,
            style_hidden: false,
            aria_hidden: false,
            is_root: false,
            sibling_count: 1,
            role: None,
            itemprop: None,
            data_ad: false,
            has_author_time: false,
            has_heading: false,
            in_article: false,
            in_main: false,
        }
    }

    pub(crate) fn from_dom(dom: &Dom, index: usize) -> StripNode {
        let node = &dom.nodes[index];
        StripNode {
            tag: node.tag.clone(),
            words: node.attribute_words(),
            text: String::new(),
            text_chars: node.total,
            link_chars: node.link_chars,
            hidden: node.hidden,
            style_hidden: node.style_hidden,
            aria_hidden: node.aria_hidden,
            is_root: false,
            sibling_count: 1,
            role: node.role.clone(),
            itemprop: node.itemprop.clone(),
            data_ad: node.data_ad,
            has_author_time: node.has_author && node.has_time,
            has_heading: node.has_heading,
            in_article: dom.has_ancestor_tag(index, "article"),
            in_main: dom.has_ancestor_tag(index, "main"),
        }
    }

    pub(crate) fn with_text(mut self, text: &str) -> StripNode {
        self.text = text.to_owned();
        self.text_chars = text.chars().count();
        self
    }

    pub(crate) fn with_links(mut self, link_chars: usize) -> StripNode {
        self.link_chars = link_chars;
        self
    }

    pub(crate) fn root(mut self) -> StripNode {
        self.is_root = true;
        self
    }

    pub(crate) fn with_siblings(mut self, count: usize) -> StripNode {
        self.sibling_count = count;
        self
    }

    pub(crate) fn with_role(mut self, role: &str) -> StripNode {
        self.role = Some(role.to_owned());
        self
    }

    pub(crate) fn hidden_inline(mut self) -> StripNode {
        self.hidden = true;
        self
    }

    fn has_word(&self, word: &str) -> bool {
        self.words.iter().any(|value| value == word)
    }
}

fn split_words(value: &str) -> Vec<String> {
    value
        .split(|character: char| character.is_whitespace() || matches!(character, '-' | '_' | '.'))
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// 剥离记录路径摘要：`标签` + 前 3 个 class 词，≤ 64 字符。
pub(crate) fn path_summary(dom: &Dom, index: usize) -> String {
    let node = &dom.nodes[index];
    let mut out = node.tag.clone();
    for word in node.class_words.iter().take(3) {
        out.push('.');
        out.push_str(word);
    }
    if out.chars().count() > STRIP_PATH_MAX {
        out = out.chars().take(STRIP_PATH_MAX).collect();
    }
    out
}

/// 阶段 1：结构标签直接剥离。
pub(crate) fn structural(node: &StripNode) -> Option<StripReason> {
    match node.tag.as_str() {
        "script" | "style" | "noscript" | "template" | "iframe" | "object" | "embed" | "svg"
        | "canvas" | "form" => Some(StripReason::Structural),
        _ => None,
    }
}

/// 阶段 1 的隐藏属性分支，`reason` 仍登记为 `structural`。
pub(crate) fn structural_hidden(node: &StripNode) -> Option<StripReason> {
    if node.hidden || node.style_hidden {
        Some(StripReason::Structural)
    } else {
        None
    }
}

/// 容器级词：只按标签剥离，class 命中不剥（避免误剥文章 header）。
const TAG_ONLY_WORDS: [&str; 5] = ["nav", "aside", "menu", "banner", "footer"];

/// 阶段 2：区域词表整词匹配；豁免标签不剥，文章内 `header` 保留。
pub(crate) fn wordlist(node: &StripNode) -> Option<StripReason> {
    if REGION_EXEMPTIONS.contains(&node.tag.as_str()) {
        return None;
    }
    if node.tag == "header" {
        if node.in_article || node.in_main {
            return None;
        }
        return Some(StripReason::Structural);
    }
    if TAG_ONLY_WORDS.contains(&node.tag.as_str()) {
        return Some(StripReason::Structural);
    }
    for word in REGION_WORDS {
        if *word == "header" {
            continue;
        }
        if node.has_word(word) {
            return Some(StripReason::Structural);
        }
    }
    None
}

/// 阶段 3：链接密度超阈值。
pub(crate) fn link_density(node: &StripNode, threshold: u8) -> Option<StripReason> {
    if node.text_chars == 0 {
        return None;
    }
    let density = (node.link_chars * 100 / node.text_chars) as u8;
    if density > threshold {
        Some(StripReason::LinkDensity)
    } else {
        None
    }
}

/// 阶段 3 的告警路径：唯一候选不应被剥，但需报告 `high_link_density`。
pub(crate) fn unique_candidate_warning(node: &StripNode, threshold: u8) -> bool {
    node.is_root && link_density(node, threshold).is_some()
}

/// 阶段 4：同父下同构兄弟 ≥3（链接密度过滤由调用方完成）。
pub(crate) fn repeated(node: &StripNode) -> Option<StripReason> {
    if node.is_root {
        return None;
    }
    if node.sibling_count >= 3 {
        Some(StripReason::Duplicate)
    } else {
        None
    }
}

/// 阶段 5：评论区域。
pub(crate) fn comment(node: &StripNode) -> Option<StripReason> {
    if node.role.as_deref() == Some("comment")
        || node.itemprop.as_deref() == Some("comment")
        || node.has_word("comment")
    {
        return Some(StripReason::Comment);
    }
    if node.has_author_time
        && node.sibling_count >= 3
        && !node.has_heading
        && node.text_chars <= COMMENT_TEXT_MAX
    {
        return Some(StripReason::Comment);
    }
    if node.tag == "div" && node.sibling_count >= 5 && node.has_word("message") {
        return Some(StripReason::Comment);
    }
    None
}

/// 阶段 6：广告。
pub(crate) fn ad(node: &StripNode) -> Option<StripReason> {
    if node.data_ad
        || node.has_word("adsbygoogle")
        || node.has_word("adslot")
        || node.has_word("advert")
        || node.has_word("sponsor")
    {
        return Some(StripReason::Ad);
    }
    if node.has_word("ad") && (node.has_word("slot") || node.has_word("banner")) {
        return Some(StripReason::Ad);
    }
    None
}

/// 阶段 7：作者简介。
pub(crate) fn author_bio(node: &StripNode) -> Option<StripReason> {
    if node.has_word("authorbio")
        || node.has_word("biography")
        || (node.has_word("author") && node.has_word("bio"))
        || (node.has_word("author") && node.text_chars < AUTHOR_BIO_TEXT_MAX)
    {
        return Some(StripReason::AuthorBio);
    }
    None
}

/// 阶段 8：隐藏元素复核。
pub(crate) fn hidden(node: &StripNode) -> Option<StripReason> {
    if node.hidden || node.aria_hidden {
        Some(StripReason::Hidden)
    } else {
        None
    }
}

/// 登录墙短语判定；仅对归一化可见文本做多词短语匹配。
pub(crate) fn login_wall(text: &str) -> bool {
    login_phrase(text).is_some()
}

/// 返回首个命中的登录墙短语（用于失败 `detail`）。
pub(crate) fn login_phrase(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    crate::rules::LOGIN_PHRASES
        .iter()
        .find(|phrase| lower.contains(&phrase.to_ascii_lowercase()))
        .copied()
}

/// 按固定顺序执行；短路返回首个原因。
pub(crate) fn strip(node: &StripNode, link_threshold: u8) -> Option<StripReason> {
    structural(node)
        .or_else(|| structural_hidden(node))
        .or_else(|| wordlist(node))
        .or_else(|| link_density(node, link_threshold))
        .or_else(|| repeated(node))
        .or_else(|| comment(node))
        .or_else(|| ad(node))
        .or_else(|| author_bio(node))
        .or_else(|| hidden(node))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wordlist_ad_not_in_header() {
        assert_eq!(wordlist(&StripNode::new("div", "header")), None);
    }

    #[test]
    fn test_wordlist_ad_slot() {
        assert_eq!(
            wordlist(&StripNode::new("div", "ad-slot")),
            Some(StripReason::Structural)
        );
    }

    #[test]
    fn test_wordlist_reading() {
        assert_eq!(wordlist(&StripNode::new("div", "reading")), None);
    }

    #[test]
    fn test_wordlist_advertorial() {
        assert_eq!(wordlist(&StripNode::new("div", "advertorial")), None);
    }

    #[test]
    fn test_article_header_kept() {
        assert_eq!(wordlist(&StripNode::new("article", "header")), None);
    }

    #[test]
    fn test_link_density_strip() {
        let node = StripNode::new("div", "").with_text("abcde").with_links(4);
        assert_eq!(link_density(&node, 50), Some(StripReason::LinkDensity));
    }

    #[test]
    fn test_unique_candidate_warning() {
        let node = StripNode::new("div", "")
            .with_text("abcde")
            .with_links(5)
            .root();
        assert!(unique_candidate_warning(&node, 50));
    }

    #[test]
    fn test_repeated_cards() {
        let node = StripNode::new("div", "card").with_siblings(3);
        assert_eq!(repeated(&node), Some(StripReason::Duplicate));
    }

    #[test]
    fn test_repeated_skip_when_root() {
        let node = StripNode::new("div", "card").with_siblings(5).root();
        assert_eq!(repeated(&node), None);
    }

    #[test]
    fn test_comment_by_siblings() {
        let node = StripNode::new("div", "message").with_siblings(5);
        assert_eq!(comment(&node), Some(StripReason::Comment));
    }

    #[test]
    fn test_comment_by_role() {
        assert_eq!(
            comment(&StripNode::new("div", "").with_role("comment")),
            Some(StripReason::Comment)
        );
    }

    #[test]
    fn test_ad_adsbygoogle() {
        assert_eq!(
            ad(&StripNode::new("ins", "adsbygoogle")),
            Some(StripReason::Ad)
        );
    }

    #[test]
    fn test_figcaption_kept() {
        let node = StripNode::new("figcaption", "");
        assert_eq!(strip(&node, 50), None);
    }

    #[test]
    fn test_author_bio_stripped() {
        assert_eq!(
            author_bio(&StripNode::new("div", "author-bio")),
            Some(StripReason::AuthorBio)
        );
    }

    #[test]
    fn test_login_wall_no_content() {
        assert!(login_wall("请登录后阅读全文"));
        assert!(login_wall("SIGN IN TO CONTINUE"));
        assert!(!login_wall("正文内容"));
    }

    #[test]
    fn test_empty_root_no_content() {
        let node = StripNode::new("div", "").root();
        assert_eq!(node.text.chars().count(), 0);
    }

    #[test]
    fn test_structural_script() {
        assert_eq!(
            structural(&StripNode::new("script", "")),
            Some(StripReason::Structural)
        );
    }

    #[test]
    fn test_hidden_inline() {
        assert_eq!(
            hidden(&StripNode::new("span", "").hidden_inline()),
            Some(StripReason::Hidden)
        );
    }
}
