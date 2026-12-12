use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::api::{
    BuildOptions, Fields, Hit, IndexDoc, IndexError, IndexErrorCode, IndexOutcome, Query,
    SearchResult, SearchStats, Warning, WarningCode,
};
use crate::normalize::{normalize, truncate_chars};
use crate::rules::{
    FLAG_ALIAS, FLAG_CANONICAL, FLAG_TAG, FLAG_TEXT, MAX_DOCS, MAX_MATCHED_TERMS, MAX_QUERY_TOKENS,
    MAX_STOPWORDS, MAX_SYNONYMS, MAX_TERMS_PER_DOC, MAX_TOKEN_CHARS, MAX_TOKENS_PER_DOC, MAX_TOP_K,
    STOPWORDS, WEIGHT_ALIAS, WEIGHT_CANONICAL, WEIGHT_TAG, WEIGHT_TEXT,
};
use crate::score::{bm25_milli, idf_milli};
use crate::tokenize::Tokenizer;

pub(crate) struct DocMeta {
    pub(crate) doc_id: String,
    pub(crate) len: u32,
}
pub(crate) type PostingMap = BTreeMap<String, (Vec<u32>, Vec<u32>, Vec<u8>)>;
pub(crate) struct TermEntry {
    pub(crate) key: Box<str>,
    pub(crate) doc: Vec<u32>,
    pub(crate) tf: Vec<u32>,
    pub(crate) flags: Vec<u8>,
}
pub(crate) struct IndexData {
    pub(crate) docs: Vec<DocMeta>,
    pub(crate) terms: Vec<TermEntry>,
    pub(crate) avg_len: u32,
    pub(crate) tokenizer: Arc<dyn Tokenizer>,
    pub(crate) truncated: bool,
}

fn err(code: IndexErrorCode, field: crate::api::Field) -> IndexError {
    IndexError {
        code,
        field: Some(field),
        detail: String::new(),
    }
}

/// 词条所属字段对应的权重。
fn weight_for(flag: u8) -> u32 {
    match flag {
        FLAG_CANONICAL => WEIGHT_CANONICAL,
        FLAG_ALIAS => WEIGHT_ALIAS,
        FLAG_TAG => WEIGHT_TAG,
        _ => WEIGHT_TEXT,
    }
}

fn push(map: &mut BTreeMap<String, (u32, u8)>, raw: &str, flag: u8, options: &BuildOptions<'_>) {
    let key = truncate_chars(&normalize(raw), MAX_TOKEN_CHARS).to_owned();
    if key.is_empty()
        || STOPWORDS.contains(&key.as_str())
        || options.stopwords.contains(&key.as_str())
    {
        return;
    }
    let mapped = options
        .synonyms
        .iter()
        .find(|(alias, _)| *alias == key)
        .map(|(_, canonical)| *canonical)
        .unwrap_or(key.as_str());
    let weight = weight_for(flag);
    let entry = map.entry(mapped.to_owned()).or_insert((0, 0));
    entry.0 = entry.0.saturating_add(weight);
    entry.1 |= flag;
}

pub(crate) fn build(
    docs: &[IndexDoc<'_>],
    options: &BuildOptions<'_>,
    tokenizer: Arc<dyn Tokenizer>,
) -> Result<IndexData, IndexError> {
    if docs.len() > MAX_DOCS {
        return Err(err(IndexErrorCode::LimitExceeded, crate::api::Field::Docs));
    }
    if options.stopwords.len() > MAX_STOPWORDS {
        return Err(err(
            IndexErrorCode::RulesInvalid,
            crate::api::Field::Stopwords,
        ));
    }
    if options.synonyms.len() > MAX_SYNONYMS {
        return Err(err(
            IndexErrorCode::RulesInvalid,
            crate::api::Field::Synonyms,
        ));
    }

    let mut seen = BTreeSet::new();
    let mut meta = Vec::with_capacity(docs.len());
    let mut global: PostingMap = BTreeMap::new();
    let mut total_tokens = 0u64;
    let mut truncated = false;
    for (index, doc) in docs.iter().enumerate() {
        if doc.doc_id.trim().is_empty()
            || doc.doc_id.chars().count() > crate::rules::MAX_DOC_ID_CHARS
            || doc
                .doc_id
                .chars()
                .any(|character| character == '\u{0}' || character == '\u{7f}')
        {
            return Err(err(IndexErrorCode::InvalidDoc, crate::api::Field::DocId));
        }
        if doc.text.chars().count() > crate::rules::MAX_TEXT_CHARS {
            return Err(err(IndexErrorCode::InvalidDoc, crate::api::Field::Text));
        }
        if !seen.insert(doc.doc_id.to_owned()) {
            return Err(err(IndexErrorCode::DuplicateDoc, crate::api::Field::DocId));
        }
        let mut local: BTreeMap<String, (u32, u8)> = BTreeMap::new();
        for term in doc.terms.iter().take(MAX_TERMS_PER_DOC) {
            push(&mut local, term, FLAG_CANONICAL, options);
        }
        for alias in doc.aliases.iter().take(MAX_TERMS_PER_DOC) {
            push(&mut local, alias, FLAG_ALIAS, options);
        }
        for tag in doc.tags.iter().take(MAX_TERMS_PER_DOC) {
            push(&mut local, tag, FLAG_TAG, options);
        }
        let mut tokens = tokenizer.cut(doc.text);
        if tokens.len() > MAX_TOKENS_PER_DOC {
            tokens.truncate(MAX_TOKENS_PER_DOC);
            truncated = true;
        }
        for token in &tokens {
            push(&mut local, token, FLAG_TEXT, options);
        }
        let len: u32 = local.values().map(|(tf, _)| *tf).sum();
        total_tokens += u64::from(len);
        meta.push(DocMeta {
            doc_id: doc.doc_id.to_owned(),
            len,
        });
        for (key, (tf, flags)) in local {
            let entry = global
                .entry(key)
                .or_insert_with(|| (Vec::new(), Vec::new(), Vec::new()));
            entry.0.push(index as u32);
            entry.1.push(tf);
            entry.2.push(flags);
        }
    }
    let terms = global
        .into_iter()
        .map(|(key, (doc, tf, flags))| TermEntry {
            key: key.into_boxed_str(),
            doc,
            tf,
            flags,
        })
        .collect();
    let count = meta.len() as u64;
    let avg_len = (total_tokens + count / 2).checked_div(count).unwrap_or(0) as u32;
    Ok(IndexData {
        docs: meta,
        terms,
        avg_len,
        tokenizer,
        truncated,
    })
}

pub(crate) fn query(data: &IndexData, query: &Query<'_>) -> IndexOutcome {
    if query.top_k == 0 || query.top_k > MAX_TOP_K {
        return Err(err(IndexErrorCode::InvalidOption, crate::api::Field::TopK));
    }
    let mut warnings = Vec::new();
    let mut raw = if !query.terms.is_empty() {
        query
            .terms
            .iter()
            .map(|term| (*term).to_owned())
            .collect::<Vec<_>>()
    } else if let Some(text) = query.text {
        data.tokenizer.cut(text)
    } else {
        return Err(err(IndexErrorCode::EmptyQuery, crate::api::Field::Text));
    };
    raw.retain(|token| !token.trim().is_empty());
    if raw.is_empty() {
        return Err(err(IndexErrorCode::EmptyQuery, crate::api::Field::Text));
    }
    let mut truncated = false;
    if raw.len() > MAX_QUERY_TOKENS {
        raw.truncate(MAX_QUERY_TOKENS);
        warnings.push(Warning {
            code: WarningCode::QueryTruncated,
            detail: String::new(),
        });
        truncated = true;
    }
    let docs = data.docs.len() as u32;
    let mut accumulated: BTreeMap<u32, (u32, Vec<String>, Fields)> = BTreeMap::new();
    for token in &raw {
        let key = normalize(token);
        let key = truncate_chars(&key, MAX_TOKEN_CHARS);
        if key.is_empty() || STOPWORDS.contains(&key) {
            continue;
        }
        if let Ok(position) = data
            .terms
            .binary_search_by(|entry| entry.key.as_ref().cmp(key))
        {
            let entry = &data.terms[position];
            let idf = idf_milli(entry.doc.len() as u32, docs);
            for (offset, doc_index) in entry.doc.iter().enumerate() {
                let len = data.docs[*doc_index as usize].len;
                let score = bm25_milli(entry.tf[offset], len, data.avg_len, idf);
                let item =
                    accumulated
                        .entry(*doc_index)
                        .or_insert((0, Vec::new(), Fields::default()));
                item.0 = item.0.saturating_add(score);
                item.1.push(entry.key.to_string());
                item.2.apply(entry.flags[offset]);
            }
        }
    }
    let mut hits = accumulated
        .into_iter()
        .map(|(index, (score, mut matched, fields))| {
            matched.sort();
            matched.dedup();
            matched.truncate(MAX_MATCHED_TERMS);
            Hit {
                doc_id: data.docs[index as usize].doc_id.clone(),
                score,
                matched_terms: matched,
                fields,
            }
        })
        .collect::<Vec<_>>();
    hits.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.doc_id.cmp(&right.doc_id))
            .then_with(|| left.matched_terms.cmp(&right.matched_terms))
    });
    if hits.len() > usize::from(query.top_k) {
        hits.truncate(usize::from(query.top_k));
        truncated = true;
    }
    warnings.truncate(crate::rules::MAX_WARNINGS);
    Ok(SearchResult {
        stats: SearchStats {
            docs_indexed: docs,
            terms_indexed: data.terms.len() as u32,
            query_tokens: raw.len() as u32,
            hits_out: hits.len() as u32,
        },
        hits,
        warnings,
        truncated,
    })
}
