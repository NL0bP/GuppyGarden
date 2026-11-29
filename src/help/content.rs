use super::Topic;
use guppy_garden::localization::{Language, language};
use std::sync::OnceLock;

fn source() -> &'static str {
    match language() {
        Language::Russian => include_str!("../../docs/Help.ru.md"),
        Language::English => include_str!("../../docs/Help.en.md"),
    }
}

pub(super) struct Chapter {
    pub topic: Topic,
    pub title: &'static str,
    pub blocks: Vec<Block>,
    title_for_search: String,
}

pub(super) struct Block {
    pub kind: Kind,
    pub text: &'static str,
    pub tip_key: Option<&'static str>,
    for_search: String,
}

pub(super) enum Kind {
    Paragraph,
    Heading,
    Bullet,
}

pub(super) struct Hit {
    pub topic: Topic,
    pub block: Option<usize>,
    pub preview: String,
}

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .replace('ё', "е")
        .replace('₁', "1")
        .replace('₂', "2")
}

pub(super) fn title() -> &'static str {
    source()
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("# "))
        .expect("manual heading")
}

pub(super) fn chapters() -> &'static [Chapter] {
    static RUSSIAN: OnceLock<Vec<Chapter>> = OnceLock::new();
    static ENGLISH: OnceLock<Vec<Chapter>> = OnceLock::new();
    let cache = match language() {
        Language::Russian => &RUSSIAN,
        Language::English => &ENGLISH,
    };
    cache.get_or_init(|| {
        let mut chapters: Vec<Chapter> = Vec::new();
        let mut pending = None;
        let mut tip_key = None;
        for line in source()
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
        {
            if let Some(key) = line
                .strip_prefix("<!-- help:")
                .and_then(|s| s.strip_suffix(" -->"))
            {
                pending = Topic::ALL.into_iter().find(|topic| topic.key() == key);
                tip_key = None;
            } else if let Some(key) = line.strip_prefix("<!-- tip:").and_then(|s| s.strip_suffix(" -->")) {
                tip_key = Some(key);
            } else if let Some(title) = line.strip_prefix("## ") {
                if let Some(topic) = pending.take() {
                    chapters.push(Chapter {
                        topic,
                        title,
                        blocks: Vec::new(),
                        title_for_search: normalize(title),
                    });
                }
            } else if let Some(chapter) = chapters.last_mut() {
                let (kind, text) = if let Some(text) = line.strip_prefix("### ") {
                    (Kind::Heading, text)
                } else if let Some(text) = line.strip_prefix("- ") {
                    (Kind::Bullet, text)
                } else {
                    (Kind::Paragraph, line)
                };
                chapter.blocks.push(Block {
                    tip_key: tip_key.take().filter(|_| matches!(kind, Kind::Heading)),
                    kind,
                    text,
                    for_search: normalize(text),
                });
            }
        }
        chapters
    })
}

fn preview(text: &str, terms: &[&str]) -> String {
    let words: Vec<_> = text.split_whitespace().collect();
    let position = words
        .iter()
        .position(|word| {
            let word = normalize(word);
            terms.iter().any(|term| word.contains(term))
        })
        .unwrap_or(0);
    let start = position.saturating_sub(2);
    let end = (start + 8).min(words.len());
    let mut excerpt = words[start..end].join(" ");
    if start > 0 {
        excerpt.insert_str(0, "… ");
    }
    if end < words.len() {
        excerpt.push_str(" …");
    }
    excerpt
}

pub(super) fn search(query: &str) -> Vec<Hit> {
    let normalized = normalize(query);
    let terms: Vec<_> = normalized.split_whitespace().collect();
    let mut hits = Vec::new();
    for chapter in chapters() {
        if terms.iter().any(|term| {
            !chapter.title_for_search.contains(term)
                && !chapter
                    .blocks
                    .iter()
                    .any(|block| block.for_search.contains(term))
        }) {
            continue;
        }
        let title_score = terms
            .iter()
            .filter(|&&term| chapter.title_for_search.contains(term))
            .count();
        let mut block_score = 0;
        let mut block = None;
        if title_score < terms.len() {
            for (i, passage) in chapter.blocks.iter().enumerate() {
                let score = terms
                    .iter()
                    .filter(|&&term| passage.for_search.contains(term))
                    .count();
                if score > block_score {
                    block_score = score;
                    block = Some(i);
                }
            }
        }
        hits.push((
            title_score,
            block_score,
            Hit {
                topic: chapter.topic,
                block,
                preview: block
                    .map(|i| preview(chapter.blocks[i].text, &terms))
                    .unwrap_or_default(),
            },
        ));
    }
    hits.sort_by_key(|(title, block, _)| std::cmp::Reverse((*title, *block)));
    hits.into_iter().map(|(_, _, hit)| hit).collect()
}
