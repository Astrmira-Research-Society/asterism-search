use crate::{Block, Coverage, Kind, Library, Paper, Work};
use anyhow::{Result, ensure};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use triviumdb::document::{
    DocumentSearchGroup, DocumentSearchQuery, DocumentVectorOptions, DocumentVectorStrategy,
};

#[derive(Deserialize, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    #[default]
    All,
    Title,
    Author,
    Body,
    Results,
}

#[derive(Deserialize, Default, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Auto,
    Exact,
    Related,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(default)]
pub struct Query {
    pub q: String,
    pub scope: Scope,
    pub kind: Option<Coverage>,
    pub mode: Mode,
    pub offset: usize,
    pub limit: usize,
}

impl Default for Query {
    fn default() -> Self {
        Self {
            q: String::new(),
            scope: Scope::All,
            kind: None,
            mode: Mode::Auto,
            offset: 0,
            limit: 12,
        }
    }
}

#[derive(Serialize, Debug)]
pub struct Results<'a> {
    pub query: String,
    pub generation: &'a str,
    pub total: usize,
    pub literal_count: usize,
    pub offset: usize,
    pub next: Option<usize>,
    pub retrieval: &'static str,
    pub items: Vec<Found<'a>>,
}
#[derive(Serialize, Debug)]
pub struct Found<'a> {
    pub work: &'a Work,
    pub revision: &'a str,
    pub matched: &'static str,
    pub early_version: Option<usize>,
    pub hits: Vec<String>,
    pub preview: Option<Preview>,
}
#[derive(Serialize, Debug)]
pub struct Preview {
    pub section: String,
    pub kind: Kind,
    pub page: Option<usize>,
    pub excerpt: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
    pub permalink: String,
    pub literal: Option<Literal>,
}

/// UTF-8 coordinates in the archived block field, not in a decorated snippet.
#[derive(Serialize, Debug)]
pub struct Literal {
    pub field: &'static str,
    pub start_byte: usize,
    pub end_byte: usize,
    pub text: String,
}
fn locate(b: &Block, re: &Regex) -> Option<Literal> {
    [("text", &b.text), ("section", &b.section)]
        .into_iter()
        .find_map(|(field, text)| {
            re.find(text).map(|m| Literal {
                field,
                start_byte: m.start(),
                end_byte: m.end(),
                text: m.as_str().into(),
            })
        })
}
#[derive(Default)]
struct Candidate {
    score: f32,
    matched: &'static str,
    early_version: Option<usize>,
    blocks: Vec<usize>,
}
impl Candidate {
    fn promote(&mut self, score: f32, field: &'static str) {
        if score > self.score {
            self.score = score;
            self.matched = field
        }
    }
}

fn normalize(q: &str) -> (String, bool) {
    let q = q.trim();
    let quoted = q
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .or_else(|| q.strip_prefix('“').and_then(|x| x.strip_suffix('”')));
    let text = quoted.unwrap_or(q).trim();
    let mut out = text;
    for prefix in [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "doi:",
        "arxiv:",
    ] {
        if text
            .get(..prefix.len())
            .is_some_and(|v| v.eq_ignore_ascii_case(prefix))
        {
            out = text[prefix.len()..].trim();
            break;
        }
    }
    (
        out.split_whitespace().collect::<Vec<_>>().join(" "),
        quoted.is_some(),
    )
}

fn pattern(text: &str) -> Result<Regex> {
    let mut exp = regex::escape(text).replace(' ', r"\s+");
    if text.contains('_') && text.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        exp = format!(r"\b{exp}\b")
    }
    Ok(RegexBuilder::new(&exp).case_insensitive(true).build()?)
}

fn literal(p: &Paper, re: &Regex, scope: Scope) -> Candidate {
    let w = &p.work;
    let mut c = Candidate::default();
    let has = |s: &str| re.is_match(s);
    let all = scope == Scope::All;
    if all {
        if [&w.doi, &w.source_url, &w.id]
            .into_iter()
            .chain(&w.concept_doi)
            .chain(&w.alternate_dois)
            .chain(w.versions.first().map(|v| &v.url))
            .any(|s| has(s))
        {
            c.promote(120., "identifier")
        }
        if w.keywords.iter().any(|s| has(s)) {
            c.promote(75., "keyword")
        }
    }
    if all || scope == Scope::Title {
        if has(&w.title) || has(&w.zh) {
            c.promote(110., "title")
        } else if let Some((i, _)) = w
            .versions
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, v)| has(&v.title) || all && (has(&v.doi) || has(&v.url)))
            && c.score < 110.
        {
            c.early_version = Some(i);
            c.promote(109., "version")
        }
    }
    if (all || scope == Scope::Author) && w.authors.iter().any(|s| has(s)) {
        c.promote(95., "author")
    }
    if all || matches!(scope, Scope::Body | Scope::Results) {
        let mut prev = "";
        let mut secondary = Vec::new();
        for (i, b) in p.blocks.iter().enumerate() {
            if !all && (scope == Scope::Results) != (b.kind == Kind::Editorial) {
                continue;
            }
            let section = prev != b.section && has(&b.section);
            prev = &b.section;
            if section || has(&b.text) {
                match b.kind {
                    Kind::Contents | Kind::Reference => {
                        secondary.push(i + 1);
                        c.promote(25., "secondary")
                    }
                    Kind::Editorial => {
                        c.blocks.push(i + 1);
                        c.promote(82., "editorial")
                    }
                    _ => {
                        c.blocks.push(i + 1);
                        c.promote(85., "passage")
                    }
                }
            }
        }
        if all && has(&w.summary) {
            c.blocks.push(0);
            c.promote(65., "abstract")
        }
        c.blocks.extend(secondary);
    }
    c
}

fn han_pairs(text: &str) -> HashSet<[char; 2]> {
    let mut out = HashSet::new();
    let mut prev = None;
    for c in text.chars() {
        if ('\u{3400}'..='\u{9fff}').contains(&c) {
            if let Some(p) = prev {
                out.insert([p, c]);
            }
            prev = Some(c);
        } else {
            prev = None
        }
    }
    out
}

fn terms(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .filter(|s| {
            !matches!(
                s.as_str(),
                "a" | "an"
                    | "the"
                    | "to"
                    | "are"
                    | "can"
                    | "how"
                    | "in"
                    | "of"
                    | "at"
                    | "on"
                    | "for"
                    | "by"
                    | "is"
                    | "and"
                    | "or"
                    | "from"
                    | "do"
                    | "does"
                    | "did"
                    | "when"
                    | "what"
                    | "why"
                    | "where"
                    | "which"
                    | "it"
                    | "be"
                    | "with"
                    | "that"
                    | "this"
                    | "was"
                    | "we"
                    | "as"
                    | "if"
                    | "there"
                    | "its"
                    | "has"
            )
        })
        .collect()
}

fn excerpt(b: &Block, re: &Regex) -> String {
    let Some(m) = re.find(&b.text) else {
        return b.text.chars().take(230).collect();
    };
    let start = b.text[..m.start()]
        .char_indices()
        .rev()
        .nth(74)
        .map_or(0, |(i, _)| i);
    let end = b.text[m.end()..]
        .char_indices()
        .nth(125)
        .map_or(b.text.len(), |(i, _)| m.end() + i);
    format!(
        "{}{}{}",
        if start > 0 { "…" } else { "" },
        &b.text[start..end],
        if end < b.text.len() { "…" } else { "" }
    )
}

// Treat a match on a complete sequence of terms as stronger than isolated
// words. Use only the block itself here, since title and heading prefixes
// are repeated across many blocks. Preserve retrieval order on ties.
fn passage_order(
    paper: &Paper,
    n: usize,
    query: &[String],
) -> std::cmp::Reverse<(bool, usize, usize)> {
    let text = if n == 0 {
        &paper.work.summary
    } else {
        &paper.blocks[n - 1].text
    };
    let words = terms(text);
    let distinct: HashSet<_> = words.iter().collect();
    let pairs: HashSet<_> = words.windows(2).collect();
    let adjacent = query
        .windows(2)
        .filter(|pair| pairs.contains(*pair))
        .count();
    let common = query.iter().filter(|term| distinct.contains(*term)).count();
    std::cmp::Reverse((n != 0, adjacent, common))
}

impl Library {
    pub fn search(&self, query: &Query) -> Result<Results<'_>> {
        ensure!(query.limit > 0, "Page size must be positive");
        let (text, quoted) = normalize(&query.q);
        let re = pattern(&text)?;
        let mut candidates: Vec<_> = self
            .papers
            .iter()
            .enumerate()
            .filter(|(_, p)| query.kind.is_none_or(|k| p.work.text_source == k))
            .map(|(i, p)| {
                let c = if text.is_empty() {
                    Candidate {
                        score: 1.,
                        matched: "catalogue",
                        ..Default::default()
                    }
                } else {
                    literal(p, &re, query.scope)
                };
                (i, c)
            })
            .collect();
        let literal_count = candidates
            .iter()
            .filter(|(_, c)| c.score > 0. && !text.is_empty())
            .count();
        let identifier = text.contains('_') || text.starts_with("10.") || text.contains("://");
        let related = !text.is_empty()
            && !quoted
            && !identifier
            && query.scope != Scope::Author
            && (query.mode == Mode::Related || query.mode == Mode::Auto && literal_count == 0);
        let retrieval = if text.is_empty() {
            "catalogue"
        } else if related && !candidates.is_empty() {
            self.related(&mut candidates, &text, query.scope)?
        } else {
            "literal"
        };
        candidates.retain(|(_, c)| c.score > 0.);
        candidates.sort_by(|a, b| b.1.score.total_cmp(&a.1.score));
        let total = candidates.len();
        let items = candidates
            .into_iter()
            .skip(query.offset)
            .take(query.limit)
            .map(|(i, c)| {
                let p = &self.papers[i];
                let revision = self.revision(i);
                let preview = c.blocks.first().and_then(|n| {
                    p.block(*n).map(|b| Preview {
                        permalink: format!("/cite/{revision}-{n}"),
                        literal: locate(&b, &re),
                        url: b.url(&p.work),
                        excerpt: excerpt(&b, &re),
                        evidence: b.evidence,
                        section: b.section,
                        kind: b.kind,
                        page: b.page,
                    })
                });
                let hits = c.blocks.iter().map(|n| format!("{revision}-{n}")).collect();
                Found {
                    work: &p.work,
                    revision,
                    matched: c.matched,
                    early_version: c.early_version,
                    hits,
                    preview,
                }
            })
            .collect();
        let end = query.offset.saturating_add(query.limit);
        Ok(Results {
            query: text,
            generation: self.info().generation,
            total,
            literal_count,
            offset: query.offset,
            next: (end < total).then_some(end),
            retrieval,
            items,
        })
    }

    fn related(
        &self,
        rows: &mut [(usize, Candidate)],
        text: &str,
        scope: Scope,
    ) -> Result<&'static str> {
        let words = terms(text);
        if matches!(scope, Scope::All | Scope::Title) {
            let pairs = han_pairs(text);
            let title_pairs: Vec<_> = rows
                .iter()
                .map(|(i, _)| han_pairs(&self.papers[*i].work.zh))
                .collect();
            let mut df = HashMap::new();
            for title in &title_pairs {
                for pair in title.intersection(&pairs) {
                    *df.entry(pair).or_insert(0) += 1;
                }
            }
            let count = rows.len() as f32;
            for ((i, c), title) in rows.iter_mut().zip(&title_pairs) {
                let weight: f32 = title
                    .intersection(&pairs)
                    .map(|k| ((count + 1.) / (df[k] as f32)).ln())
                    .sum();
                let names = terms(&self.papers[*i].work.title);
                let overlap = words.iter().filter(|w| names.contains(w)).count() as f32;
                let score = weight * 3. + overlap * 12. / (words.len().max(1) as f32).sqrt();
                c.promote(score.min(55.), "related-title");
            }
        }
        if scope == Scope::Title {
            return Ok("lexical");
        }
        let sources: HashMap<_, _> = rows
            .iter()
            .enumerate()
            .map(|(r, (i, _))| (&self.papers[*i].work.id, r))
            .collect();
        let mut query = DocumentSearchQuery {
            text: words.join(" "),
            source_ids: sources.keys().map(|s| (*s).clone()).collect(),
            kinds: match scope {
                Scope::Body => vec!["body".into()],
                Scope::Results => vec!["editorial".into()],
                _ => vec!["body".into(), "abstract".into(), "editorial".into()],
            },
            max_documents: rows.len(),
            ..Default::default()
        };
        let mut merge = |groups: Vec<DocumentSearchGroup>, weight: f32| {
            for (rank, g) in groups.into_iter().enumerate() {
                let c = &mut rows[sources[&g.source_id]].1;
                if !c.matched.is_empty() && !c.matched.starts_with("related") {
                    continue;
                }
                let addition = weight / (1. + rank as f32 / 3.);
                c.promote((c.score + addition).min(60.), "related");
                for hit in g.hits {
                    if let Some(k) = hit.block_key.and_then(|s| s.parse::<usize>().ok())
                        && !c.blocks.contains(&k)
                    {
                        c.blocks.push(k)
                    }
                }
            }
        };
        if !words.is_empty() {
            merge(self.db.search_documents(&query)?.groups, 14.);
        }
        let mut retrieval = "lexical";
        if let Some(provider) = &self.embedder {
            query.text.clear();
            let result = provider.query(text).and_then(|v| {
                Ok(self.db.search_documents_vector(
                    &query,
                    &v,
                    &DocumentVectorOptions {
                        strategy: DocumentVectorStrategy::Exact,
                        ..Default::default()
                    },
                )?)
            });
            match result {
                Ok(hits) => {
                    merge(hits.groups, 12.);
                    retrieval = "hybrid";
                }
                Err(_) => retrieval = "lexical-fallback",
            }
        }
        for (index, c) in rows {
            if c.matched == "related" && c.blocks.len() > 1 {
                c.blocks
                    .sort_by_cached_key(|n| passage_order(&self.papers[*index], *n, &words));
            }
        }
        Ok(retrieval)
    }
}
