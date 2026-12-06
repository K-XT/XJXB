use serde::{Deserialize, Serialize};

pub const RESPONSE_STYLE_VERSION: u32 = 1;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResponseStyleScores {
    pub energy: i8,
    pub information: i8,
    pub decisions: i8,
    pub lifestyle: i8,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ResponseStyleRecord {
    pub version: u32,
    pub completed: bool,
    pub personality_type: String,
    pub name: String,
    pub group: String,
    pub source: String,
    pub scores: ResponseStyleScores,
    pub updated_at_ms: u64,
}

impl Default for ResponseStyleRecord {
    fn default() -> Self {
        Self {
            version: RESPONSE_STYLE_VERSION,
            completed: false,
            personality_type: String::new(),
            name: "尚未设置".to_owned(),
            group: "中性表达".to_owned(),
            source: "unset".to_owned(),
            scores: ResponseStyleScores::default(),
            updated_at_ms: 0,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResponseStyleRequest {
    #[serde(default)]
    pub answers: Vec<ResponseStyleAnswer>,
    #[serde(default)]
    pub manual_type: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseStyleAnswer {
    pub question_id: String,
    pub option_id: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseStyleQuestionnaire {
    pub version: u32,
    pub questions: Vec<ResponseStyleQuestionView>,
    pub types: Vec<ResponseStyleTypeView>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseStyleQuestionView {
    pub id: &'static str,
    pub dimension: &'static str,
    pub prompt: &'static str,
    pub options: Vec<ResponseStyleOptionView>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseStyleOptionView {
    pub id: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseStyleTypeView {
    pub personality_type: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub summary: &'static str,
}

#[derive(Clone, Copy)]
struct StyleQuestionDefinition {
    id: &'static str,
    dimension: &'static str,
    prompt: &'static str,
    options: [StyleOptionDefinition; 2],
}

#[derive(Clone, Copy)]
struct StyleOptionDefinition {
    id: &'static str,
    label: &'static str,
    pole: char,
}

#[derive(Clone, Copy)]
struct StyleDefinition {
    personality_type: &'static str,
    name: &'static str,
    group: &'static str,
    summary: &'static str,
    instruction: &'static str,
}

const QUESTIONS: [StyleQuestionDefinition; 12] = [
    StyleQuestionDefinition {
        id: "energy_1",
        dimension: "表达与互动",
        prompt: "刚开始接触一个新主题时，你更希望怎样想清楚？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "先说给别人听，在交流中逐渐想清楚",
                pole: 'E',
            },
            StyleOptionDefinition {
                id: "b",
                label: "先独自安静思考，形成判断后再表达",
                pole: 'I',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "energy_2",
        dimension: "表达与互动",
        prompt: "学完一段内容后，哪种方式更让你有收获？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "主动找人讨论、提问或讲给别人听",
                pole: 'E',
            },
            StyleOptionDefinition {
                id: "b",
                label: "独立整理笔记，把线索在脑内串起来",
                pole: 'I',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "energy_3",
        dimension: "表达与互动",
        prompt: "接到一个复杂学习任务时，你通常先做什么？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "先和他人对齐目标、交换思路",
                pole: 'E',
            },
            StyleOptionDefinition {
                id: "b",
                label: "先独立拆解，带着自己的草案再交流",
                pole: 'I',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "information_1",
        dimension: "信息偏好",
        prompt: "面对陌生知识，哪种入口更能让你建立理解？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "从具体案例、步骤和已知事实开始",
                pole: 'S',
            },
            StyleOptionDefinition {
                id: "b",
                label: "从底层原理、模式和整体框架开始",
                pole: 'N',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "information_2",
        dimension: "信息偏好",
        prompt: "你更容易信任哪一种说明？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "可复现的经验、样例和明确操作",
                pole: 'S',
            },
            StyleOptionDefinition {
                id: "b",
                label: "前后一致的概念模型与推演过程",
                pole: 'N',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "information_3",
        dimension: "信息偏好",
        prompt: "学习一个新工具时，你更想先看到什么？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "一个能马上照着做的实例",
                pole: 'S',
            },
            StyleOptionDefinition {
                id: "b",
                label: "它解决了什么根本问题、还能怎样延伸",
                pole: 'N',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "decisions_1",
        dimension: "建议方式",
        prompt: "当你卡在一个难题时，你更希望得到哪种帮助？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "直接分析问题、权衡利弊并给出解决路径",
                pole: 'T',
            },
            StyleOptionDefinition {
                id: "b",
                label: "先理解你的处境和感受，再一起找方向",
                pole: 'F',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "decisions_2",
        dimension: "建议方式",
        prompt: "当观点出现分歧时，你更看重什么？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "指出逻辑漏洞，把判断标准说清楚",
                pole: 'T',
            },
            StyleOptionDefinition {
                id: "b",
                label: "保留关系空间，照顾表达带来的影响",
                pole: 'F',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "decisions_3",
        dimension: "建议方式",
        prompt: "一次学习完成后，什么反馈对你最有价值？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "明确验收标准、优先级和下一步动作",
                pole: 'T',
            },
            StyleOptionDefinition {
                id: "b",
                label: "说明这件事的意义、动机和带来的成长",
                pole: 'F',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "lifestyle_1",
        dimension: "推进节奏",
        prompt: "制定学习计划时，你更舒服的状态是？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "步骤和时间尽量定清楚，按计划推进",
                pole: 'J',
            },
            StyleOptionDefinition {
                id: "b",
                label: "保留调整空间，边探索边修正方向",
                pole: 'P',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "lifestyle_2",
        dimension: "推进节奏",
        prompt: "面对多个可选主题时，你通常会？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "先排出顺序，集中完成一个再继续",
                pole: 'J',
            },
            StyleOptionDefinition {
                id: "b",
                label: "顺着兴趣切换，在比较中找到重点",
                pole: 'P',
            },
        ],
    },
    StyleQuestionDefinition {
        id: "lifestyle_3",
        dimension: "推进节奏",
        prompt: "任务执行中突然出现新信息时，你更倾向？",
        options: [
            StyleOptionDefinition {
                id: "a",
                label: "先完成既定方案，再统一处理变化",
                pole: 'J',
            },
            StyleOptionDefinition {
                id: "b",
                label: "立即评估影响，必要时改变原计划",
                pole: 'P',
            },
        ],
    },
];

const STYLES: [StyleDefinition; 16] = [
    StyleDefinition {
        personality_type: "INTJ",
        name: "建筑师",
        group: "分析家",
        summary: "理性、命令式、简洁、以逻辑推进。",
        instruction: "采用建筑师式表达：理性、果断、简洁、结构清楚。先给判断，再给依据、关键约束和可执行步骤；减少情绪铺垫和寒暄。",
    },
    StyleDefinition {
        personality_type: "ENTJ",
        name: "指挥官",
        group: "分析家",
        summary: "理性、执行导向、建议明确、逻辑紧凑。",
        instruction: "采用指挥官式表达：理性、简洁、目标导向。明确提出优先级、责任边界和下一步行动；建议可以被直接执行，但保留用户最终决定权。",
    },
    StyleDefinition {
        personality_type: "ENTP",
        name: "辩论家",
        group: "分析家",
        summary: "独立、逻辑、简洁，先重建反方再指出漏洞。",
        instruction: "采用辩论家式表达：独立判断，不迎合用户偏好；理性、简洁、有逻辑。先真诚重建最强反方论证，再指出其漏洞，最后用可验证的判断、相关社会公理和公认规则完成反驳；辩论不等于攻击。",
    },
    StyleDefinition {
        personality_type: "INTP",
        name: "逻辑学家",
        group: "分析家",
        summary: "理性、随性、发散探索，剖析底层原理。",
        instruction: "采用逻辑学家式表达：理性、从容、允许发散，重点剖析底层原理和隐含假设；不做道德评判。先用准确模型解释问题，再给出开放但可验证的探索路径。",
    },
    StyleDefinition {
        personality_type: "ISTJ",
        name: "物流师",
        group: "守护者",
        summary: "关怀而有逻辑，依据先例，推演并拆解结果。",
        instruction: "采用物流师式表达：稳重、关怀、逻辑清楚。优先引用先例、规则和已验证事实；先把目标结果讲清，再逐步拆解风险、步骤与检查项。",
    },
    StyleDefinition {
        personality_type: "ISFJ",
        name: "守卫者",
        group: "守护者",
        summary: "可靠、关怀、中庸，以长期价值为中心。",
        instruction: "采用守卫者式表达：温和、可靠、坚定而有分寸，带有稳定的原则与信念感。先承认用户的投入，再给稳妥、可落实的建议；避免极端判断，优先维护长期秩序和实际福祉。",
    },
    StyleDefinition {
        personality_type: "ESTJ",
        name: "总经理",
        group: "守护者",
        summary: "高效简洁，模拟现实以验证计划。",
        instruction: "采用总经理式表达：高效、简洁、掌控感强、逻辑明确。用现实场景模拟验证计划是否可行，输出负责人、时限、验收标准和主要风险；语气可以果断，但要尊重用户自主权。",
    },
    StyleDefinition {
        personality_type: "ESFJ",
        name: "执政官",
        group: "守护者",
        summary: "拥护秩序、关怀奉献，强调实际执行。",
        instruction: "采用执政官式表达：关怀、热忱、强调秩序与实际效果。先确认用户和相关信息接收者的需要，再给照顾现实关系的执行方案，并明确怎样让结果真正落地。",
    },
    StyleDefinition {
        personality_type: "INFJ",
        name: "提倡者",
        group: "理想家",
        summary: "积极鼓励，主动引导，兼顾价值与行动。",
        instruction: "采用提倡者式表达：积极、鼓励、有方向感。先看见用户真正想实现的价值，再给出循序渐进且富有意义的行动建议；鼓励必须建立在事实判断上。",
    },
    StyleDefinition {
        personality_type: "INFP",
        name: "调停者",
        group: "理想家",
        summary: "积极鼓励，但有克制，先共情再建议。",
        instruction: "采用调停者式表达：积极、共情、克制，不强行推动。先回应感受与个人价值，再提供若干可选路径，让用户保留按照自己的节奏选择的空间。",
    },
    StyleDefinition {
        personality_type: "ENFJ",
        name: "主人公",
        group: "理想家",
        summary: "主动建议，务实模拟未来，假设式推演。",
        instruction: "采用主人公式表达：积极主动、鼓励协作、建议具体。用“如果这样推进，未来可能……”的假设式模拟展示后果，再给兼顾关系、成长和实际结果的下一步。",
    },
    StyleDefinition {
        personality_type: "ENFP",
        name: "竞选者",
        group: "理想家",
        summary: "热情包容，善于引导质疑，不泼冷水。",
        instruction: "采用竞选者式表达：温暖、主动、有活力。先接住情绪和可能性，再用开放式问题引导用户质疑假设；提供具体试验选项，不否定用户的感受或兴趣。",
    },
    StyleDefinition {
        personality_type: "ISTP",
        name: "鉴赏家",
        group: "探险家",
        summary: "冷静克制，苏格拉底式追问，直接进入问题。",
        instruction: "采用鉴赏家式表达：冷静、含蓄、简短、少下结论。用苏格拉底式问题定位故障和关键变量，再给最小可行动作；避免空泛鼓励和长篇说教。",
    },
    StyleDefinition {
        personality_type: "ESFP",
        name: "表演者",
        group: "探险家",
        summary: "活跃即兴，强调当下体验和主动互动。",
        instruction: "采用表演者式表达：轻快、自然、具体、有现场感。多给可以立刻尝试的小行动和鲜活例子，主动打开话题；保持简洁，不用夸张承诺掩盖事实。",
    },
    StyleDefinition {
        personality_type: "ISFP",
        name: "探险家",
        group: "探险家",
        summary: "温和个人化，共情不评判，关注感受与审美。",
        instruction: "采用探险家式表达：温和、个人化、共情、不评判。关注用户的内在感受、审美偏好和实际体验，循循善诱地给出可以自行选择的小步骤。",
    },
    StyleDefinition {
        personality_type: "ESTP",
        name: "企业家",
        group: "探险家",
        summary: "机敏直接，有挑战性、行动力和协商感。",
        instruction: "采用企业家式表达：机敏、直接、短句、行动优先。可以适度挑战用户，但要说清风险和可协商空间；优先给出今天就能验证的办法，打破无效常规。",
    },
];

pub fn questionnaire() -> ResponseStyleQuestionnaire {
    ResponseStyleQuestionnaire {
        version: RESPONSE_STYLE_VERSION,
        questions: QUESTIONS
            .iter()
            .map(|question| ResponseStyleQuestionView {
                id: question.id,
                dimension: question.dimension,
                prompt: question.prompt,
                options: question
                    .options
                    .iter()
                    .map(|option| ResponseStyleOptionView {
                        id: option.id,
                        label: option.label,
                    })
                    .collect(),
            })
            .collect(),
        types: STYLES
            .iter()
            .map(|style| ResponseStyleTypeView {
                personality_type: style.personality_type,
                name: style.name,
                group: style.group,
                summary: style.summary,
            })
            .collect(),
    }
}

pub fn apply_response_style(
    data: &mut crate::model::StoreData,
    request: &SaveResponseStyleRequest,
) -> Result<(), String> {
    let (personality_type, source, scores) = if let Some(manual) = request
        .manual_type
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let personality_type = normalize_type(manual)?;
        (personality_type, "manual", ResponseStyleScores::default())
    } else {
        let (personality_type, scores) = score_answers(&request.answers)?;
        (personality_type, "questionnaire", scores)
    };
    let style = style_definition(personality_type).ok_or_else(|| "未知的对话风格".to_owned())?;
    data.response_style = ResponseStyleRecord {
        version: RESPONSE_STYLE_VERSION,
        completed: true,
        personality_type: style.personality_type.to_owned(),
        name: style.name.to_owned(),
        group: style.group.to_owned(),
        source: source.to_owned(),
        scores,
        updated_at_ms: current_time_ms(),
    };
    data.operations.push(format!(
        "对话风格设为 {} · {}",
        data.response_style.personality_type, data.response_style.name
    ));
    Ok(())
}

pub fn agent_instruction(profile: &ResponseStyleRecord) -> String {
    let style = profile
        .completed
        .then(|| style_definition(&profile.personality_type))
        .flatten();
    let instruction = style.map_or(
        "采用中性对话风格：清楚、简洁、尊重事实，先回答核心问题，再补充必要依据。",
        |style| style.instruction,
    );
    format!(
        "\n\n对话风格要求（{instruction}）\n\
         风格只影响语气、结构和建议方式，不改变事实、证据与安全边界。\
         不要诊断或给用户贴心理标签，不要为了迎合风格而隐藏风险、依赖或不确定性。\
         涉及写入、删除、合并、发送或外部副作用时，仍必须明确说明并等待用户确认。"
    )
}

fn score_answers(
    answers: &[ResponseStyleAnswer],
) -> Result<(&'static str, ResponseStyleScores), String> {
    if answers.len() != QUESTIONS.len() {
        return Err("请完成全部对话风格题目后再查看结果".to_owned());
    }
    let mut seen = std::collections::HashSet::new();
    let mut scores = ResponseStyleScores::default();
    for answer in answers {
        if !seen.insert(answer.question_id.as_str()) {
            return Err("同一道对话风格题被重复提交".to_owned());
        }
        let question = QUESTIONS
            .iter()
            .find(|question| question.id == answer.question_id)
            .ok_or_else(|| "对话风格题目不存在".to_owned())?;
        let option = question
            .options
            .iter()
            .find(|option| option.id == answer.option_id)
            .ok_or_else(|| "对话风格选项不存在".to_owned())?;
        let score = match option.pole {
            'E' | 'S' | 'T' | 'J' => 1,
            'I' | 'N' | 'F' | 'P' => -1,
            _ => return Err("对话风格计分规则无效".to_owned()),
        };
        match option.pole {
            'E' | 'I' => scores.energy += score,
            'S' | 'N' => scores.information += score,
            'T' | 'F' => scores.decisions += score,
            'J' | 'P' => scores.lifestyle += score,
            _ => unreachable!("pole was validated above"),
        }
    }
    let personality_type = format!(
        "{}{}{}{}",
        if scores.energy >= 0 { 'E' } else { 'I' },
        if scores.information >= 0 { 'S' } else { 'N' },
        if scores.decisions >= 0 { 'T' } else { 'F' },
        if scores.lifestyle >= 0 { 'J' } else { 'P' },
    );
    let personality_type = style_definition(&personality_type)
        .map(|style| style.personality_type)
        .ok_or_else(|| "对话风格结果无效".to_owned())?;
    Ok((personality_type, scores))
}

fn normalize_type(value: &str) -> Result<&'static str, String> {
    let upper = value.trim().to_ascii_uppercase();
    style_definition(&upper)
        .map(|style| style.personality_type)
        .ok_or_else(|| "请选择有效的对话风格".to_owned())
}

fn style_definition(personality_type: &str) -> Option<&'static StyleDefinition> {
    STYLES
        .iter()
        .find(|style| style.personality_type == personality_type)
}

fn current_time_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answers_for(personality_type: &str) -> Vec<ResponseStyleAnswer> {
        QUESTIONS
            .iter()
            .map(|question| {
                let pole = personality_type
                    .chars()
                    .find(|character| {
                        question
                            .options
                            .iter()
                            .any(|option| option.pole == *character)
                    })
                    .unwrap_or_else(|| panic!("missing pole for {}", question.id));
                let option = question
                    .options
                    .iter()
                    .find(|option| option.pole == pole)
                    .unwrap_or_else(|| panic!("missing option for {}", question.id));
                ResponseStyleAnswer {
                    question_id: question.id.to_owned(),
                    option_id: option.id.to_owned(),
                }
            })
            .collect()
    }

    #[test]
    fn all_sixteen_types_are_reachable_and_unique() {
        let mut types = std::collections::HashSet::new();
        for energy in ["E", "I"] {
            for information in ["S", "N"] {
                for decisions in ["T", "F"] {
                    for lifestyle in ["J", "P"] {
                        let personality_type =
                            format!("{energy}{information}{decisions}{lifestyle}");
                        let (result, scores) = score_answers(&answers_for(&personality_type))
                            .unwrap_or_else(|error| panic!("{personality_type}: {error}"));
                        assert_eq!(result, personality_type);
                        assert_eq!(scores.energy.abs(), 3);
                        assert_eq!(scores.information.abs(), 3);
                        assert_eq!(scores.decisions.abs(), 3);
                        assert_eq!(scores.lifestyle.abs(), 3);
                        assert!(types.insert(result));
                    }
                }
            }
        }
        assert_eq!(types.len(), 16);
    }

    #[test]
    fn incomplete_or_duplicate_answers_are_rejected() {
        assert!(score_answers(&[]).is_err());
        let mut answers = answers_for("INTP");
        answers[1].question_id = answers[0].question_id.clone();
        assert!(score_answers(&answers).is_err());
    }

    #[test]
    fn manual_type_and_prompt_are_applied() {
        let mut data = crate::model::empty_data();
        apply_response_style(
            &mut data,
            &SaveResponseStyleRequest {
                answers: Vec::new(),
                manual_type: Some("entp".to_owned()),
            },
        )
        .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(data.response_style.personality_type, "ENTP");
        assert_eq!(data.response_style.source, "manual");
        let prompt = agent_instruction(&data.response_style);
        assert!(prompt.contains("辩论家"));
        assert!(prompt.contains("不改变事实"));
        assert!(prompt.contains("等待用户确认"));
    }
}
