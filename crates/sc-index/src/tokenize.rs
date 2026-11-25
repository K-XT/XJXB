//! 分词端口与 jieba-rs 适配（CJK 主通道，ASCII 由 jieba 一并切出）。
use jieba_rs::Jieba;
pub trait Tokenizer: Send + Sync {
    fn cut(&self, text: &str) -> Vec<String>;
    fn name(&self) -> &'static str;
}
pub struct JiebaTokenizer {
    jieba: Jieba,
}
impl JiebaTokenizer {
    pub fn new() -> Self {
        Self {
            jieba: Jieba::new(),
        }
    }
}
impl Default for JiebaTokenizer {
    fn default() -> Self {
        Self::new()
    }
}
impl Tokenizer for JiebaTokenizer {
    fn cut(&self, text: &str) -> Vec<String> {
        self.jieba
            .cut(text, false)
            .into_iter()
            .filter(|token| {
                token
                    .word
                    .chars()
                    .any(|character| character.is_alphanumeric())
            })
            .map(|token| token.word.to_owned())
            .collect()
    }
    fn name(&self) -> &'static str {
        "jieba"
    }
}
