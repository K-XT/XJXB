use std::collections::HashSet;

const MIN_NAME_CHARS: usize = 2;
const MAX_NAME_CHARS: usize = 40;
const MIN_DEFINITION_CHARS: usize = 20;
const MAX_DEFINITION_CHARS: usize = 240;

#[derive(Clone, Debug)]
pub struct QualityAssessment {
    pub score: u8,
    pub level: &'static str,
    pub issues: Vec<String>,
}

#[cfg(test)]
pub fn assess(
    name: &str,
    definition: &str,
    quote: &str,
    source_text: &str,
    document_title: &str,
    ocr_needs_review: bool,
) -> QualityAssessment {
    assess_with_context(
        name,
        definition,
        quote,
        source_text,
        document_title,
        ocr_needs_review,
        "Concept",
    )
}

pub fn assess_with_context(
    name: &str,
    definition: &str,
    quote: &str,
    source_text: &str,
    document_title: &str,
    ocr_needs_review: bool,
    kp_type: &str,
) -> QualityAssessment {
    let name = clean(name);
    let definition = clean(definition);
    let quote = clean(quote);
    let source = normalize(source_text);
    let title = normalize(document_title);
    let name_chars = name.chars().count();
    let definition_chars = definition.chars().count();
    let mut issues = Vec::new();
    let mut score = 100i16;

    if !(MIN_NAME_CHARS..=MAX_NAME_CHARS).contains(&name_chars) {
        issues.push(format!(
            "名称长度应在 {MIN_NAME_CHARS}–{MAX_NAME_CHARS} 字之间"
        ));
        score -= 35;
    } else if name_chars < 4 && !supported_short_name(&name, &definition, &quote, kp_type) {
        issues.push("短名称缺少类型、定义或原文依据支持".to_owned());
        score -= 40;
    }
    if definition_chars < MIN_DEFINITION_CHARS {
        issues.push(format!(
            "定义少于 {MIN_DEFINITION_CHARS} 字，无法独立说明概念"
        ));
        score -= 35;
    } else if definition_chars > MAX_DEFINITION_CHARS {
        issues.push(format!(
            "定义超过 {MAX_DEFINITION_CHARS} 字，可能只是原文段落"
        ));
        score -= 25;
    }
    if normalize(&name) == normalize(&definition) {
        issues.push("名称与定义完全相同".to_owned());
        score -= 55;
    }
    if is_metadata_fragment(&name) || is_metadata_fragment(&definition) {
        issues.push("内容是文档元数据或字段标签".to_owned());
        score -= 80;
    }
    if !title.is_empty() && normalize(&name) == title {
        issues.push("名称只是文章标题".to_owned());
        score -= 50;
    }
    if !title.is_empty() && normalize(&definition) == title {
        issues.push("定义只是重复文章标题".to_owned());
        score -= 55;
    }
    if looks_like_question_start(&name) || looks_like_question_start(&definition) {
        issues.push("内容以题号、选项或作答要求开头".to_owned());
        score -= 60;
    }
    if contains_blank_placeholder(&name) || contains_blank_placeholder(&definition) {
        issues.push("内容包含填空横线或异常占位符".to_owned());
        score -= 65;
    }
    if contains_context_dependency(&definition) {
        issues.push("定义依赖“上文/材料/由此可知”等上下文，不能独立理解".to_owned());
        score -= 30;
    }
    if contains_narrative_fragment(&name) {
        issues.push("名称仍是叙述句片段，不是可独立识别的概念名".to_owned());
        score -= 70;
    }
    if name.ends_with('了') || name.starts_with("楼主") || name.starts_with("提问者") {
        issues.push("名称包含对话或叙述残片".to_owned());
        score -= 70;
    }
    if is_observation_sentence(&definition) {
        issues.push("定义只是观察结果，没有说明概念本身".to_owned());
        score -= 30;
    }
    if ends_incomplete(&definition) {
        issues.push("定义疑似在句子中途截断".to_owned());
        score -= 45;
    }
    if has_too_many_structural_markers(&name) {
        issues.push("名称包含过多题号、标点或段落标记".to_owned());
        score -= 45;
    }
    if quote.is_empty() {
        issues.push("缺少原文依据".to_owned());
        score -= 70;
    } else if !source.contains(&normalize(&quote)) {
        issues.push("引用无法在来源正文中定位".to_owned());
        score -= 70;
    }
    if adds_unsupported_directional_relation(&definition, &quote) {
        issues.push("定义加入了依据中未明确出现的方向、增减或快慢关系".to_owned());
        score -= 35;
    }
    if definition_eq_large_source_portion(&definition, &source) {
        issues.push("定义几乎整段复制原文，缺少独立提炼".to_owned());
        score -= 25;
    }
    if quote.chars().count() > 220 {
        issues.push("引用过长，未聚焦到直接证据".to_owned());
        score -= 10;
    }
    if repeated_punctuation(&name) {
        issues.push("名称包含异常重复标点".to_owned());
        score -= 20;
    }
    if duplicate_parts(&name) {
        issues.push("名称包含重复片段".to_owned());
        score -= 20;
    }
    if ocr_needs_review {
        issues.push("OCR 区域尚未人工校对".to_owned());
        score = score.min(59);
    }

    let score = score.clamp(0, 100) as u8;
    let level = if score >= 85 && issues.is_empty() {
        "high"
    } else if score >= 60 {
        "needs_review"
    } else {
        "low"
    };
    QualityAssessment {
        score,
        level,
        issues,
    }
}

pub fn is_ready(quality: &str) -> bool {
    matches!(quality, "high" | "verified")
}

pub fn near_duplicate_key(value: &str) -> String {
    normalize(value)
        .replace('₀', "0")
        .replace('₁', "1")
        .replace('₂', "2")
        .replace('₃', "3")
        .replace('₄', "4")
        .replace('₅', "5")
        .replace('₆', "6")
        .replace('₇', "7")
        .replace('₈', "8")
        .replace('₉', "9")
        .replace('ₙ', "n")
        .chars()
        .filter(|character| {
            !character.is_whitespace()
                && !matches!(
                    character,
                    '{' | '}' | '(' | ')' | '[' | ']' | '_' | '-' | '—' | '…' | '.' | ':'
                )
        })
        .collect()
}

pub fn is_metadata_fragment(value: &str) -> bool {
    let compact = value.trim().to_lowercase();
    let Some((label, _)) = compact.split_once([':', '：']) else {
        return false;
    };
    matches!(
        label.trim(),
        "类型" | "难度" | "标签" | "作者" | "来源" | "日期" | "时间" | "摘要" | "关键词"
    )
}

fn supported_short_name(name: &str, definition: &str, quote: &str, kp_type: &str) -> bool {
    matches!(kp_type, "Concept" | "Method" | "Case" | "Tool")
        && definition.chars().count() >= MIN_DEFINITION_CHARS
        && normalize(quote).contains(&normalize(name))
}

fn clean(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

fn looks_like_question_start(value: &str) -> bool {
    let trimmed = value.trim_start();
    let mut chars = trimmed.chars();
    let first = chars.next();
    let second = chars.next();
    if first.is_some_and(|value| value.is_ascii_digit())
        && second.is_some_and(|value| matches!(value, '.' | '、' | ')' | '）' | '．'))
    {
        return true;
    }
    [
        "下列",
        "请选择",
        "请回答",
        "根据材料",
        "根据上文",
        "由此可知",
        "阅读材料",
        "作答",
        "选项",
    ]
    .iter()
    .any(|prefix| trimmed.starts_with(prefix))
        || matches!(
            first,
            Some(
                '①' | '②'
                    | '③'
                    | '④'
                    | '⑤'
                    | '⑥'
                    | '⑦'
                    | '⑧'
                    | '⑨'
                    | '⑩'
                    | 'A'
                    | 'B'
                    | 'C'
                    | 'D'
            )
        ) && trimmed.chars().nth(1).is_none_or(char::is_whitespace)
}

fn contains_blank_placeholder(value: &str) -> bool {
    value.contains("____")
        || value.contains("＿＿")
        || value.contains("（ ）")
        || value.contains("( )")
        || value.contains("……")
}

fn contains_context_dependency(value: &str) -> bool {
    [
        "根据上文",
        "由此可知",
        "上文提到",
        "材料中",
        "该段",
        "作者认为",
        "本节",
        "示例展示",
    ]
    .iter()
    .any(|marker| value.starts_with(marker))
}

fn contains_narrative_fragment(value: &str) -> bool {
    [
        "本节介绍",
        "示例展示",
        "展示了如何",
        "会返回",
        "时会返回",
        "依次",
        "配置文件按",
        "调用方应当",
        "综合来看",
        "购买前",
        "建议确认",
        "是否支持",
        "正在",
        "使得",
        "使用",
        "要求",
        "可以",
        "能够",
        "进行",
        "得到",
        "返回",
        "展示",
        "覆盖",
        "采用",
        "支持",
        "包含",
        "需要",
        "认为",
        "成为",
        "完成",
    ]
    .iter()
    .any(|marker| value.contains(marker))
        || value.ends_with('并')
        || (value.chars().count() > 6 && value.contains('让'))
        || (value.chars().count() > 12 && value.contains('的'))
}

fn is_observation_sentence(value: &str) -> bool {
    ["显示", "表明", "观察到", "记录到"]
        .iter()
        .any(|marker| value.contains(marker))
        && !value.contains("是指")
        && !value.contains("用于")
        && !value.contains("定义为")
}

fn ends_incomplete(value: &str) -> bool {
    let trimmed = value.trim_end();
    trimmed.ends_with('的')
        || trimmed.ends_with('而')
        || trimmed.ends_with('但')
        || trimmed.ends_with('并')
        || trimmed.ends_with('则')
        || trimmed.ends_with('即')
        || trimmed.ends_with('了')
}

fn has_too_many_structural_markers(value: &str) -> bool {
    value
        .chars()
        .filter(|character| {
            matches!(
                character,
                '.' | '、' | '，' | ',' | '；' | ';' | '：' | ':' | '“' | '”'
            )
        })
        .count()
        > 6
}

fn definition_eq_large_source_portion(definition: &str, source: &str) -> bool {
    let definition = normalize(definition);
    if definition.chars().count() < 120 {
        return false;
    }
    source
        .find(&definition)
        .is_some_and(|_| definition.chars().count() * 100 >= source.chars().count() * 18)
}

fn adds_unsupported_directional_relation(definition: &str, quote: &str) -> bool {
    let definition = normalize(definition);
    let quote = normalize(quote);
    [
        &["延长", "缩短", "拉长"][..],
        &["增加", "减少"][..],
        &["提高", "提升", "降低", "下降"][..],
        &["扩大", "缩小"][..],
        &["加快", "减慢"][..],
    ]
    .iter()
    .any(|group| {
        group.iter().any(|marker| definition.contains(marker))
            && !group.iter().any(|marker| quote.contains(marker))
    })
}

fn repeated_punctuation(value: &str) -> bool {
    let chars = value.chars().collect::<Vec<_>>();
    chars.windows(3).any(|window| {
        window[0] == window[1]
            && window[1] == window[2]
            && matches!(window[0], '.' | '，' | ',' | '、' | '；' | ';')
    })
}

fn duplicate_parts(value: &str) -> bool {
    let parts = value
        .split(['，', ',', '；', ';', '。'])
        .map(normalize)
        .filter(|part| part.chars().count() >= 6)
        .collect::<Vec<_>>();
    let unique = parts.iter().collect::<HashSet<_>>();
    unique.len() < parts.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_exam_fragments_and_title_duplicates() {
        let question = assess(
            "4. 第⑤段中“精神功能”在文中",
            "4. 第⑤段中“精神功能”在文中指的是________________。",
            "4. 第⑤段中“精神功能”在文中指的是________________。",
            "4. 第⑤段中“精神功能”在文中指的是________________。",
            "试卷解析",
            false,
        );
        assert_eq!(question.level, "low");
        assert!(!is_ready(question.level));

        let duplicate = assess(
            "费曼学习法",
            "费曼学习法",
            "费曼学习法",
            "费曼学习法是一种学习方法。",
            "费曼学习法",
            false,
        );
        assert_eq!(duplicate.level, "low");
    }

    #[test]
    fn accepts_complete_independent_card() {
        let result = assess(
            "费曼学习法的四步闭环",
            "先写下已知内容，再向没有背景知识的人解释，定位解释中断处并回查资料，最后简化表达后重新讲解。",
            "费曼学习法强调先明确概念，再用自己的语言解释，随后定位卡点并回到资料补全。",
            "费曼学习法强调先明确概念，再用自己的语言解释，随后定位卡点并回到资料补全。它不是简单复述。",
            "费曼学习法",
            false,
        );
        assert_eq!(result.level, "high");
        assert!(result.issues.is_empty());
    }

    #[test]
    fn short_domain_concept_is_accepted_with_supporting_context() {
        let result = assess_with_context(
            "特征值",
            "矩阵作用于某个向量后只改变其长度、不改变方向的标量倍数。",
            "特征值表示矩阵作用于特征向量时产生的标量倍数。",
            "矩阵 A 的特征值表示矩阵作用于特征向量时产生的标量倍数。",
            "线性代数",
            false,
            "Concept",
        );
        assert_eq!(result.level, "high");
        assert!(result.issues.is_empty());
    }

    #[test]
    fn metadata_fields_are_rejected_even_when_short() {
        let result = assess_with_context(
            "类型：Concept",
            "这是文档自动生成的类型字段，不是独立知识点定义。",
            "类型：Concept",
            "类型：Concept 难度：3 标签：特征值",
            "资料",
            false,
            "Concept",
        );
        assert!(!is_ready(result.level));
        assert!(result.issues.iter().any(|issue| issue.contains("元数据")));
    }

    #[test]
    fn rejects_reversed_or_unsupported_relation_not_present_in_quote() {
        let result = assess(
            "间隔复习评级机制",
            "复习时先回忆再看答案；低评级会延长间隔，高评级则缩短。",
            "先回忆，再看答案。你的评级只影响该知识点下次出现时间。",
            "先回忆，再看答案。你的评级只影响该知识点下次出现时间。",
            "复习界面",
            false,
        );
        assert!(!is_ready(result.level));
        assert!(
            result
                .issues
                .iter()
                .any(|issue| issue.contains("方向、增减或快慢关系"))
        );
    }

    #[test]
    fn near_duplicate_key_normalizes_formula_notation() {
        assert_eq!(
            near_duplicate_key("称数列 aₙ"),
            near_duplicate_key("称数列 {a_n}")
        );
    }
}
