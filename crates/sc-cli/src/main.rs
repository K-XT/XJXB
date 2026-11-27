//! 职责：无头调试与回归入口。
//! 组件：CLI（宿主辅助）。
//! 本 crate 不做：替代业务 crate 实现规则。

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sc_gateway::{
    ChatMessage, ChatRequest, ChatRole, FinishReason, Gateway, MockGateway, ModelInfo,
    ResponseFormat, RetryDecision, RetryPolicy, StreamEvent, aggregate_stream, map_cloud_error,
};
use sc_parser::api::{Block, ParseOptions, ParseOutcome, ParseRequest};
use sc_tools::{KpExtractOptions, KpExtractOutcome, kp_extract};

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let Some(command) = args.first().map(String::as_str) else {
        print_usage();
        return Err("缺少子命令".to_owned());
    };
    match command {
        "parse" => command_parse(&args[1..]),
        "extract" => command_extract(&args[1..]),
        "gateway-check" => command_gateway_check(),
        "help" | "--help" | "-h" => {
            print_usage();
            Ok(())
        }
        other => Err(format!("未知子命令：{other}\n\n{}", usage())),
    }
}

fn command_parse(args: &[String]) -> Result<(), String> {
    let (path, output) = input_and_output(args)?;
    let document = parse_file(&path)?;
    let rendered = render_blocks(&document.blocks);
    if let Some(output) = output {
        if let Some(parent) = output.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("无法创建输出目录：{error}"))?;
        }
        std::fs::write(&output, rendered.as_bytes())
            .map_err(|error| format!("无法写入 {}：{error}", output.display()))?;
        println!("written={}", output.display());
    } else {
        print!("{rendered}");
    }
    println!(
        "format={:?} confidence={} blocks={} chars={}",
        document.stats.format,
        document.confidence,
        document.stats.block_count,
        document.stats.char_count
    );
    Ok(())
}

fn command_extract(args: &[String]) -> Result<(), String> {
    let path = args
        .iter()
        .find(|arg| !arg.starts_with("--"))
        .map(PathBuf::from)
        .ok_or_else(|| "extract 需要输入文件路径".to_owned())?;
    let trace = args.iter().any(|arg| arg == "--trace");
    let document = parse_file(&path)?;
    let extracted = match kp_extract(&document, &KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => result,
        KpExtractOutcome::Err(error) => {
            return Err(format!("kp_extract failed: {}", error.code));
        }
    };
    println!(
        "title={}\ncandidates={} dropped={} merged={}",
        document.metadata.title,
        extracted.stats.candidates_out,
        extracted.stats.candidates_dropped,
        extracted.stats.duplicates_merged
    );
    for (index, candidate) in extracted.candidates.iter().enumerate() {
        println!(
            "{}. {} [{} · 难度{}]",
            index + 1,
            candidate.canonical_name,
            candidate.kp_type.as_str(),
            candidate.difficulty.value()
        );
        if let Some(definition) = candidate.definition.as_deref() {
            println!("   definition={}", one_line(definition));
        }
        println!("   quote={}", one_line(&candidate.quote));
        if trace {
            println!(
                "   block={} signals={}",
                candidate.block_index,
                candidate
                    .signals
                    .iter()
                    .map(|signal| signal.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            );
        }
    }
    for warning in extracted.warnings.warnings {
        println!("warning={}", warning.code);
    }
    Ok(())
}

fn command_gateway_check() -> Result<(), String> {
    let model = ModelInfo {
        id: "mock-tool-model".to_owned(),
        supports_tool_call: true,
        supports_json_object: true,
        max_input_tokens: 128_000,
        max_output_tokens: 8_192,
    };
    let mut gateway = MockGateway::new(vec![model]);
    let expected = aggregate_stream([
        StreamEvent::TextDelta {
            delta: "检查".to_owned(),
            request_id: Some("rid-check".to_owned()),
        },
        StreamEvent::ToolCallDelta {
            index: 0,
            id: Some("call-1".to_owned()),
            name: Some("tree_query".to_owned()),
            arguments_delta: "{\"node\":\"root\"}".to_owned(),
        },
        StreamEvent::Done {
            finish_reason: FinishReason::ToolCalls,
            request_id: Some("rid-check".to_owned()),
            credit: Some(3),
        },
    ]);
    gateway.push_result(expected.clone());
    let actual = gateway
        .chat(ChatRequest {
            model: "mock-tool-model".to_owned(),
            messages: vec![ChatMessage::text(ChatRole::User, "检查网关")],
            tools: Vec::new(),
            response_format: ResponseFormat::JsonObject,
            max_output_tokens: 512,
            stream: true,
        })
        .map_err(|error| error.to_string())?;
    if actual != expected {
        return Err("Mock Gateway 回放结果不一致".to_owned());
    }
    let mapped = map_cloud_error("gateway_overloaded", Some("rid-check".to_owned()), None);
    let retry = RetryPolicy::default().decide(&mapped, 0);
    if !matches!(retry, RetryDecision::After { .. }) {
        return Err("网关重试策略未按预期工作".to_owned());
    }
    println!(
        "models={} requests={} text={} tool={} finish={:?} credit={} error={} retry={:?}",
        gateway
            .list_models()
            .map_err(|error| error.to_string())?
            .len(),
        gateway.requests().len(),
        actual.text,
        actual
            .tool_calls
            .first()
            .map(|call| call.name.as_str())
            .unwrap_or("none"),
        actual.finish_reason,
        actual.credit.unwrap_or_default(),
        mapped.code(),
        retry
    );
    Ok(())
}

fn parse_file(path: &Path) -> Result<sc_parser::api::ParseDocument, String> {
    let bytes =
        std::fs::read(path).map_err(|error| format!("无法读取 {}：{error}", path.display()))?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned);
    let options = ParseOptions {
        format_hint: file_name,
        ..ParseOptions::default()
    };
    let request = ParseRequest {
        html_bytes: &bytes,
        url: None,
        content_type: content_type_for(path),
        options,
    };
    match sc_parser::pipeline::parse(&request) {
        ParseOutcome::Ok(document) => Ok(document),
        ParseOutcome::Err(error) => Err(format!(
            "parse {} failed: {}{}",
            path.display(),
            error.code,
            error
                .detail
                .as_deref()
                .map(|detail| format!(" ({detail})"))
                .unwrap_or_default()
        )),
    }
}

fn content_type_for(path: &Path) -> Option<&'static str> {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => Some("text/html"),
        "md" | "markdown" => Some("text/markdown"),
        "pdf" => Some("application/pdf"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        _ => None,
    }
}

fn input_and_output(args: &[String]) -> Result<(PathBuf, Option<PathBuf>), String> {
    let mut input = None;
    let mut output = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                index += 1;
                output = args.get(index).map(PathBuf::from);
                if output.is_none() {
                    return Err("--out 缺少路径".to_owned());
                }
            }
            flag if flag.starts_with("--") => {
                return Err(format!("parse 不支持参数：{flag}"));
            }
            value => input = Some(PathBuf::from(value)),
        }
        index += 1;
    }
    let input = input.ok_or_else(|| "parse 需要输入文件路径".to_owned())?;
    Ok((input, output))
}

fn render_blocks(blocks: &[Block]) -> String {
    let mut output = String::new();
    for block in blocks {
        match block {
            Block::Heading { level, text } => {
                output.push_str(&format!("{} {text}\n\n", "#".repeat(usize::from(*level))));
            }
            Block::Paragraph { text } => output.push_str(&format!("{text}\n\n")),
            Block::ListItem { ordered, text } => {
                output.push_str(&format!("{}{text}\n", if *ordered { "1. " } else { "- " }));
            }
            Block::Quote { text } => output.push_str(&format!("> {text}\n\n")),
            Block::CodeBlock { lang, text } => {
                output.push_str(&format!(
                    "```{}\n{text}\n```\n\n",
                    lang.as_deref().unwrap_or_default()
                ));
            }
            Block::Footnote { text } => output.push_str(&format!("[^] {text}\n\n")),
            Block::TableRow { cells } => {
                output.push_str(&format!("| {} |\n", cells.join(" | ")));
            }
        }
    }
    output
}

fn one_line(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(240)
        .collect()
}

fn usage() -> &'static str {
    "用法：
  sc-cli parse <file> [--out <file>]
  sc-cli extract <file> [--trace]
  sc-cli gateway-check
  sc-cli help"
}

fn print_usage() {
    println!("{}", usage());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_core_block_types() {
        let blocks = vec![
            Block::Heading {
                level: 2,
                text: "标题".to_owned(),
            },
            Block::Paragraph {
                text: "正文".to_owned(),
            },
            Block::ListItem {
                ordered: false,
                text: "项目".to_owned(),
            },
        ];
        let rendered = render_blocks(&blocks);
        assert!(rendered.contains("## 标题"));
        assert!(rendered.contains("正文"));
        assert!(rendered.contains("- 项目"));
    }

    #[test]
    fn mock_gateway_contract_is_stable() {
        let result = sc_gateway::ChatResult {
            text: "ok".to_owned(),
            tool_calls: Vec::new(),
            finish_reason: Some(FinishReason::Stop),
            request_id: None,
            credit: None,
        };
        assert_eq!(result.text, "ok");
        assert!(matches!(
            map_cloud_error("model_down", None, None),
            sc_gateway::GatewayError::Upstream { .. }
        ));
    }
}
