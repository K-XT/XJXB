mod support;

use sc_index::api::{BuildOptions, Index, IndexDoc, Query};
use sc_index::rules::{SYNONYMS, WEIGHT_ALIAS, WEIGHT_CANONICAL, WEIGHT_TAG, WEIGHT_TEXT};
use support::fake_tokenizer;

/// 同一词分别落在四类字段时，命中标记必须如实反映来源。
#[test]
fn idx_all_four_field_flags_are_reported() {
    let docs = [IndexDoc::with_fields(
        "d",
        "",
        &["标准名"],
        &["别名"],
        &["标签"],
    )];
    let index = Index::build_with_tokenizer(&docs, &BuildOptions::default(), fake_tokenizer())
        .unwrap_or_else(|error| panic!("build: {error:?}"));
    let result = index
        .query(&Query::from_terms(&["标准名", "别名", "标签"], 10))
        .unwrap_or_else(|error| panic!("query: {error:?}"));
    let hit = result
        .hits
        .first()
        .unwrap_or_else(|| panic!("expected hit"));
    assert!(hit.fields.canonical, "canonical flag");
    assert!(hit.fields.alias, "alias flag");
    assert!(hit.fields.tag, "tag flag");
    assert_eq!(hit.matched_terms.len(), 3);
}

/// 字段权重必须严格递增：canonical > alias > tag > text。
#[test]
fn idx_field_weights_are_ordered() {
    assert!(WEIGHT_CANONICAL > WEIGHT_ALIAS);
    assert!(WEIGHT_ALIAS > WEIGHT_TAG);
    assert!(WEIGHT_TAG > WEIGHT_TEXT);

    // 同一查询词只落在不同字段时，得分应按权重排序。
    let docs = [
        IndexDoc::with_fields("canonical", "", &["目标词"], &[], &[]),
        IndexDoc::with_fields("alias", "", &[], &["目标词"], &[]),
        IndexDoc::with_fields("tag", "", &[], &[], &["目标词"]),
        IndexDoc::with_fields("text", "目标词", &[], &[], &[]),
    ];
    let index = Index::build_with_tokenizer(&docs, &BuildOptions::default(), fake_tokenizer())
        .unwrap_or_else(|error| panic!("build: {error:?}"));
    let hits = index
        .query(&Query::from_terms(&["目标词"], 10))
        .unwrap_or_else(|error| panic!("query: {error:?}"));
    let order: Vec<&str> = hits.hits.iter().map(|hit| hit.doc_id.as_str()).collect();
    assert_eq!(order, vec!["canonical", "alias", "tag", "text"]);
}

/// 默认 BuildOptions 必须带上规则表里的同义词，不再需要调用方显式传入。
#[test]
fn idx_default_options_apply_rule_synonyms() {
    assert_eq!(BuildOptions::default().synonyms, SYNONYMS);

    let docs = [IndexDoc::with_fields("a", "", &["ai"], &[], &[])];
    let index = Index::build_with_tokenizer(&docs, &BuildOptions::default(), fake_tokenizer())
        .unwrap_or_else(|error| panic!("build: {error:?}"));
    // 别名 ai 被映射为「人工智能」，用规范名查询必须命中。
    let result = index
        .query(&Query::from_terms(&["人工智能"], 5))
        .unwrap_or_else(|error| panic!("query: {error:?}"));
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].doc_id, "a");
    assert!(result.hits[0].fields.canonical);
}

/// 显式传空同义词表时不得套用规则表，保证调用方可以关掉映射。
#[test]
fn idx_empty_synonyms_disable_mapping() {
    let options = BuildOptions {
        stopwords: &[],
        synonyms: &[],
    };
    let docs = [IndexDoc::with_fields("a", "", &["ai"], &[], &[])];
    let index = Index::build_with_tokenizer(&docs, &options, fake_tokenizer())
        .unwrap_or_else(|error| panic!("build: {error:?}"));
    let result = index
        .query(&Query::from_terms(&["人工智能"], 5))
        .unwrap_or_else(|error| panic!("query: {error:?}"));
    assert!(result.hits.is_empty());
}

/// 别名与标签超过上限时按 MAX_TERMS_PER_DOC 截断，不影响 canonical。
#[test]
fn idx_alias_and_tag_respect_term_limit() {
    let aliases: Vec<String> = (0..30).map(|index| format!("alias{index}")).collect();
    let tags: Vec<String> = (0..30).map(|index| format!("tag{index}")).collect();
    let alias_refs: Vec<&str> = aliases.iter().map(String::as_str).collect();
    let tag_refs: Vec<&str> = tags.iter().map(String::as_str).collect();
    let docs = [IndexDoc::with_fields("a", "", &[], &alias_refs, &tag_refs)];
    let index = Index::build_with_tokenizer(&docs, &BuildOptions::default(), fake_tokenizer())
        .unwrap_or_else(|error| panic!("build: {error:?}"));
    // 每类最多 20 个，总计不超过 40。
    assert!(
        index.terms_indexed() <= 40,
        "terms={}",
        index.terms_indexed()
    );
}
