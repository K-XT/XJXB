//! 抽取流水线：G-0…G-12 串行短路；顺序即失败优先级。

use crate::api::{
    Block, FailureCode, NullObserver, ParseDocument, ParseEvent, ParseFailure, ParseObserver,
    ParseOptions, ParseOutcome, ParseRequest, PartialStats, Stage, Warning, WarningCode,
};
use crate::internal::blocks::{self, BlockInput};
use crate::internal::candidate::{self, Candidate};
use crate::internal::confidence;
use crate::internal::decode;
use crate::internal::documents;
use crate::internal::dom::{self, Dom};
use crate::internal::format::{self, FormatDecision};
use crate::internal::metadata::{self, MetadataInput};
use crate::internal::precheck;
use crate::internal::signature;
use crate::internal::stats::{self, StripLog};
use crate::internal::strip::{self, StripNode};
use crate::internal::text;
use crate::rules::REPEATED_LINK_DENSITY;

const CONTAINER_TAGS: [&str; 6] = ["article", "main", "section", "div", "td", "body"];
const TEXT_BLOCK_TAGS: [&str; 11] = [
    "p",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "li",
    "blockquote",
    "pre",
    "figcaption",
];

/// 解析 HTML 字节为正文块序列与元数据。
pub fn parse(request: &ParseRequest<'_>) -> ParseOutcome {
    parse_observed(request, &NullObserver)
}

/// 与 `parse` 一致，并把阶段事件发送给观察者。
pub fn parse_observed(request: &ParseRequest<'_>, observer: &dyn ParseObserver) -> ParseOutcome {
    if let Err(field) = request.options.validate() {
        return fail(FailureCode::InvalidOption, Some(field));
    }
    if request.html_bytes.len() > request.options.max_input_bytes {
        return fail(FailureCode::TooLarge, Some("input_bytes"));
    }

    let dispatch = format::dispatch(request.html_bytes, &request.options, request.content_type);
    if dispatch.decision != FormatDecision::Html {
        return documents::parse_document(
            request.html_bytes,
            dispatch,
            &request.options,
            request.content_type,
            request.url,
        );
    }

    let decoded = match decode::decode(request.html_bytes, &request.options, request.content_type) {
        Ok(value) => value,
        Err(code) => return fail(code, None),
    };
    let decoded_chars = text::char_count(&decoded.text);
    emit(observer, Stage::Decode, 0, decoded_chars, "decode");

    if let Err(code) = precheck::check_upper_bounds(&decoded.dom_text, &request.options) {
        return fail(code, None);
    }
    emit(observer, Stage::Precheck, 0, decoded_chars, "precheck");

    let document = dom::parse_document(&decoded.dom_text);
    let tree = dom::build(&document);
    emit(observer, Stage::Dom, tree.node_count, decoded_chars, "dom");
    if tree.node_count > request.options.max_nodes {
        return fail(FailureCode::TooLarge, Some("node_count"));
    }
    if tree.max_depth_seen > request.options.max_depth {
        return fail(FailureCode::TooDeep, Some("max_depth_seen"));
    }

    let meta_input = MetadataInput {
        og_title: tree.meta.og_title.clone(),
        title_tag: tree.meta.title_tag.clone(),
        h1: tree.meta.h1.clone(),
        meta_author: tree.meta.meta_author.clone(),
        rel_author: tree.meta.rel_author.clone(),
        class_author: tree.meta.class_author.clone(),
        bio_author: tree.meta.bio_author.clone(),
        og_time: tree.meta.og_time.clone(),
        time_tag: tree.meta.time_tag.clone(),
        html_lang: tree.meta.html_lang.clone(),
        meta_lang: tree.meta.meta_lang.clone(),
        reference_year: request.options.reference_year,
    };
    let mut meta_result = metadata::extract(&meta_input);
    if meta_result.metadata.title.trim().is_empty() {
        let (title, source) = crate::internal::documents::metadata::fallback_title(
            None,
            request.options.format_hint.as_deref(),
        );
        if title.is_empty() {
            return fail(FailureCode::TitleMissing, None);
        }
        meta_result.metadata.title = title;
        meta_result.sources.title = source.to_owned();
    }

    let root = match choose_root(&tree, &request.options) {
        Some(index) => index,
        None => {
            let detail = strip::login_phrase(&tree.page_text).unwrap_or("empty_root");
            return fail(FailureCode::NoContent, Some(detail));
        }
    };
    emit(
        observer,
        Stage::Candidate,
        root + 1,
        tree.nodes[root].total,
        "root",
    );

    let mut stripped = vec![false; tree.nodes.len()];
    let mut strip_log = StripLog::default();
    strip_all(&tree, root, &request.options, &mut stripped, &mut strip_log);
    emit(
        observer,
        Stage::Strip,
        strip_log.stripped_region_count(),
        strip_log.stripped_char_count(),
        "strip",
    );

    let root_plain = tree.nodes[root].plain();
    let stripped_chars = strip_log.stripped_char_count();
    let kept_plain = root_plain.saturating_sub(stripped_chars);
    if kept_plain < request.options.min_text_chars
        && let Some(phrase) = strip::login_phrase(&tree.page_text)
    {
        return fail(FailureCode::NoContent, Some(phrase));
    }

    let (output, table_dropped) = extract_blocks(&tree, root, &stripped, &request.options);
    if output.is_empty() {
        return fail(FailureCode::NoContent, Some("empty_root"));
    }
    let rendered = text::render_text(&output);
    let output_chars = text::char_count(&rendered);
    emit(
        observer,
        Stage::Blocks,
        output.len(),
        output_chars,
        "blocks",
    );
    if output_chars < request.options.min_text_chars {
        return fail(FailureCode::NoContent, None);
    }
    if output_chars > request.options.max_output_chars {
        return fail(FailureCode::TooLarge, Some("output_chars"));
    }

    let value = confidence::for_root(&tree, root, output.len(), stripped_chars);
    if value < request.options.min_confidence {
        let mut failure =
            ParseFailure::new(FailureCode::ExtractionBelowThreshold, Some("confidence"));
        failure.stats = Some(PartialStats {
            input_bytes: request.html_bytes.len(),
            node_count: Some(tree.node_count),
            max_depth_seen: Some(tree.max_depth_seen),
            confidence: Some(value),
        });
        return ParseOutcome::Err(failure);
    }

    let mut warnings = meta_result.warnings;
    if table_dropped {
        warnings.push(Warning {
            code: WarningCode::TableDropped,
            detail: None,
            count: 1,
        });
    }
    if tree.nodes[root].link_density() > request.options.link_density_threshold {
        warnings.push(Warning {
            code: WarningCode::HighLinkDensity,
            detail: None,
            count: 1,
        });
    }

    let statistics = stats::build_stats(
        request.html_bytes.len(),
        tree.node_count,
        tree.max_depth_seen,
        output.len(),
        output_chars,
        &strip_log,
        decoded.unknown_entity_count,
        meta_result.sources,
    );

    ParseOutcome::Ok(ParseDocument {
        blocks: output,
        text: rendered,
        metadata: meta_result.metadata,
        confidence: value,
        warnings,
        stats: statistics,
    })
}

fn choose_root(tree: &Dom, options: &ParseOptions) -> Option<usize> {
    let candidates: Vec<Candidate> = tree
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| is_container(node))
        .filter(|(_, node)| node.plain() >= options.min_text_chars)
        .map(|(index, node)| Candidate::from_node(index, node))
        .collect();
    candidate::select_root(&candidates, options.min_text_chars)
}

fn is_container(node: &dom::DomNode) -> bool {
    CONTAINER_TAGS.contains(&node.tag.as_str())
        || node.itemprop.as_deref() == Some("articleBody")
        || matches!(node.role.as_deref(), Some("main") | Some("article"))
}

fn strip_all(
    tree: &Dom,
    root: usize,
    options: &ParseOptions,
    stripped: &mut [bool],
    log: &mut StripLog,
) {
    let end = subtree_end(tree, root);
    let threshold = options.link_density_threshold;

    pass(tree, root, end, stripped, log, |_, node| {
        strip::structural(node)
    });
    pass(tree, root, end, stripped, log, |_, node| {
        strip::structural_hidden(node)
    });
    pass(tree, root, end, stripped, log, |_, node| {
        strip::wordlist(node)
    });
    pass(tree, root, end, stripped, log, |index, node| {
        if matches!(tree.nodes[index].tag.as_str(), "article" | "main") {
            None
        } else {
            strip::link_density(node, threshold)
        }
    });
    pass_repeated(tree, root, end, stripped, log);
    pass_comment(tree, root, end, stripped, log);
    pass(tree, root, end, stripped, log, |_, node| strip::ad(node));
    pass(tree, root, end, stripped, log, |_, node| {
        strip::author_bio(node)
    });
    pass(tree, root, end, stripped, log, |_, node| {
        strip::hidden(node)
    });
}

fn pass<F>(
    tree: &Dom,
    start: usize,
    end: usize,
    stripped: &mut [bool],
    log: &mut StripLog,
    decide: F,
) where
    F: Fn(usize, &StripNode) -> Option<crate::api::StripReason>,
{
    let mut index = start;
    let mut skip = start;
    while index < end {
        if stripped[index] {
            skip = subtree_end(tree, index);
            index += 1;
            continue;
        }
        if index < skip || index == start {
            index += 1;
            continue;
        }
        let node = StripNode::from_dom(tree, index);
        if let Some(reason) = decide(index, &node) {
            mark(tree, stripped, log, index, reason);
            skip = subtree_end(tree, index);
        }
        index += 1;
    }
}

fn pass_repeated(tree: &Dom, root: usize, end: usize, stripped: &mut [bool], log: &mut StripLog) {
    let mut parent = root;
    while parent < end {
        if stripped[parent] {
            parent = subtree_end(tree, parent);
            continue;
        }
        let children = tree.nodes[parent].children.clone();
        if children.len() >= 3 {
            let counts = signature::sibling_same_counts(tree, parent);
            for (slot, child) in children.iter().enumerate() {
                if stripped[*child] || counts[slot] < 3 {
                    continue;
                }
                if tree.nodes[*child].link_density() > REPEATED_LINK_DENSITY {
                    mark(
                        tree,
                        stripped,
                        log,
                        *child,
                        crate::api::StripReason::Duplicate,
                    );
                }
            }
        }
        parent += 1;
    }
}

fn pass_comment(tree: &Dom, root: usize, end: usize, stripped: &mut [bool], log: &mut StripLog) {
    let mut index = root + 1;
    while index < end {
        if stripped[index] {
            index = subtree_end(tree, index);
            continue;
        }
        let node = &tree.nodes[index];
        if node.role.as_deref() == Some("comment") || node.itemprop.as_deref() == Some("comment") {
            mark(tree, stripped, log, index, crate::api::StripReason::Comment);
        }
        index += 1;
    }

    let mut parent = root;
    while parent < end {
        if stripped[parent] {
            parent = subtree_end(tree, parent);
            continue;
        }
        let children = tree.nodes[parent].children.clone();
        if children.len() >= 3 {
            let counts = signature::sibling_same_counts(tree, parent);
            for (slot, child) in children.iter().enumerate() {
                if stripped[*child] || counts[slot] < 3 {
                    continue;
                }
                let node = &tree.nodes[*child];
                if node.has_author
                    && node.has_time
                    && !node.has_heading
                    && node.total <= crate::rules::COMMENT_TEXT_MAX
                {
                    mark(
                        tree,
                        stripped,
                        log,
                        *child,
                        crate::api::StripReason::Comment,
                    );
                }
            }
        }
        parent += 1;
    }
}

fn mark(
    tree: &Dom,
    stripped: &mut [bool],
    log: &mut StripLog,
    index: usize,
    reason: crate::api::StripReason,
) {
    if stripped[index] {
        return;
    }
    stripped[index] = true;
    let path = strip::path_summary(tree, index);
    log.push_with_path(reason, tree.nodes[index].total, &path);
}

fn extract_blocks(
    tree: &Dom,
    root: usize,
    stripped: &[bool],
    options: &ParseOptions,
) -> (Vec<Block>, bool) {
    let end = subtree_end(tree, root);
    let mut output = Vec::new();
    let mut table_dropped = false;
    let mut index = root;
    while index < end {
        if stripped[index] {
            index = subtree_end(tree, index);
            continue;
        }
        let node = &tree.nodes[index];
        if node.tag == "img" {
            if options.keep_image_alt
                && let Some(alt) = &node.alt
                && blocks::keep_alt(alt)
            {
                let input = BlockInput::new("p", alt);
                if let Some(block) = blocks::render(&input, options) {
                    output.push(block);
                }
            }
            index += 1;
            continue;
        }
        let tag = if node.tag == "tr" {
            if !options.keep_tables {
                table_dropped = true;
            }
            "row"
        } else if is_footnote(tree, index) {
            "footnote"
        } else if TEXT_BLOCK_TAGS.contains(&node.tag.as_str()) {
            node.tag.as_str()
        } else {
            index += 1;
            continue;
        };
        let input = BlockInput {
            tag: tag.to_owned(),
            text: blocks::text_of(tree, index),
            lang: node.lang.clone(),
            ordered: node
                .parent
                .map(|p| tree.nodes[p].tag == "ol")
                .unwrap_or(false),
            footnote_index: None,
            cells: node.cells.clone(),
            alt: node.alt.clone(),
        };
        if let Some(block) = blocks::render(&input, options) {
            output.push(block);
        }
        index += 1;
    }
    if output.is_empty() {
        let plain = blocks::collapse_whitespace(&tree.nodes[root].text);
        if !plain.is_empty() {
            output.push(Block::Paragraph { text: plain });
        }
    }
    (output, table_dropped)
}

fn is_footnote(tree: &Dom, index: usize) -> bool {
    if !matches!(tree.nodes[index].tag.as_str(), "li" | "p") {
        return false;
    }
    let mut cursor = tree.nodes[index].parent;
    while let Some(parent) = cursor {
        let node = &tree.nodes[parent];
        if node.role.as_deref() == Some("doc-endnotes")
            || node
                .class_words
                .iter()
                .any(|word| matches!(word.as_str(), "footnote" | "footnotes" | "endnotes"))
        {
            return true;
        }
        cursor = node.parent;
    }
    false
}

fn subtree_end(tree: &Dom, index: usize) -> usize {
    index + tree.nodes[index].tags + 1
}

fn fail(code: FailureCode, detail: Option<&str>) -> ParseOutcome {
    ParseOutcome::Err(ParseFailure::new(code, detail))
}

fn emit(
    observer: &dyn ParseObserver,
    stage: Stage,
    nodes: usize,
    chars: usize,
    note: &'static str,
) {
    observer.on_event(&ParseEvent {
        stage,
        nodes,
        chars,
        note,
    });
}
