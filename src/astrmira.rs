//! Adapter for the research society's already published site.
use crate::{Block, Collection, Coverage, Kind, Paper, Work, collection::hash};
use anyhow::{Context, Result, ensure};
use scraper::{ElementRef, Html, Selector};
use serde::Deserialize;
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Deserialize)]
struct Results {
    results: Vec<Finding>,
}
#[derive(Deserialize)]
struct Finding {
    id: String,
    title: String,
    statement: String,
    source: Option<String>,
    page: usize,
    evidence: String,
}

pub fn read(root: &Path) -> Result<Collection> {
    let rows: Vec<Value> = serde_json::from_slice(
        &fs::read(root.join("dist/research/index.json"))
            .context("Expected a built Astrmira checkout with dist/research/index.json")?,
    )?;
    let titles: Value = serde_json::from_slice(&fs::read(root.join("src/i18n/zh.json"))?)?;
    let mut papers = Vec::new();
    for mut row in rows {
        let names = row["authors"]
            .as_array()
            .context("Missing author list")?
            .iter()
            .map(|a| a["name"].clone())
            .collect();
        row["authors"] = Value::Array(names);
        let result_count = row["resultCount"].as_u64().unwrap_or(0);
        let mut work: Work = serde_json::from_value(row)?;
        let id = &work.id;
        ensure!(
            !id.is_empty()
                && id
                    .bytes()
                    .all(|c| c.is_ascii_digit() || c.is_ascii_alphabetic() || c == b'-'),
            "Invalid Astrmira ID {id}"
        );
        work.zh = titles["titles"][id].as_str().unwrap_or_default().to_owned();
        let mut blocks = Vec::new();
        if work.text_source != Coverage::AbstractOnly {
            ensure!(
                work.license == "cc-by-4.0",
                "Check reuse permissions for {id} ({}) before importing its text",
                work.license
            );
            let dir = root.join("content").join(id);
            let html = work.text_source == Coverage::Typeset;
            let path = dir.join(if html { "article.html" } else { "pages.json" });
            let raw = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
            work.source_sha256 = Some(hash(raw.as_bytes()));
            blocks = if html { article(&raw) } else { pages(&raw)? };
        }
        if result_count > 0 {
            let path = root.join("dist/papers").join(id).join("metadata.json");
            let index: Results = serde_json::from_slice(&fs::read(&path)?)
                .with_context(|| path.display().to_string())?;
            ensure!(
                index.results.len() as u64 == result_count,
                "Result count mismatch for {id}"
            );
            blocks.extend(index.results.into_iter().map(|r| Block {
                kind: Kind::Editorial,
                anchor: Some(format!("result-{}", r.id)),
                section: match r.source {
                    Some(source) => format!("{} · {source}", r.title),
                    None => r.title,
                },
                text: r.statement,
                page: Some(r.page),
                evidence: Some(r.evidence),
            }));
        }
        papers.push(Paper { work, blocks });
    }
    let mut examples = Vec::new();
    for term in ["ordinary_binary_three_reduction", "149.86 ms"] {
        if papers
            .iter()
            .any(|p| p.blocks.iter().any(|b| b.text.contains(term)))
        {
            examples.push([term.into(), term.into()]);
        }
    }
    if papers.iter().any(|p| p.work.zh.contains("磁化率")) {
        examples.push(["磁化率".into(), "susceptibility".into()]);
    }
    Ok(Collection {
        name: "Astrmira Research Society".into(),
        zh: "星芒研究社文库".into(),
        examples,
        papers,
    })
}

fn append(el: ElementRef, s: &mut String) {
    for child in el.children() {
        if let Some(text) = child.value().as_text() {
            s.push_str(text);
        } else if let Some(e) = ElementRef::wrap(child) {
            match e.value().name() {
                "aside" | "button" | "script" | "style" | "svg" | "canvas" => {}
                "br" => s.push(' '),
                "td" | "th" => {
                    if !s.trim().is_empty() {
                        s.push_str(" · ")
                    }
                    append(e, s)
                }
                "math" | "span"
                    if e.value().name() == "math" || e.value().classes().any(|x| x == "math") =>
                {
                    s.push('⟦');
                    if let Some(t) = e.attr("alttext") {
                        s.push_str(t)
                    } else {
                        append(e, s)
                    }
                    s.push('⟧');
                }
                _ => append(e, s),
            }
        }
    }
}

fn article(raw: &str) -> Vec<Block> {
    let doc = Html::parse_fragment(raw);
    let elements = Selector::parse("h2,h3,h4,p,li,figcaption,caption,tr,pre").unwrap();
    let nested = Selector::parse("p,li").unwrap();
    let mut blocks = Vec::new();
    let mut section = String::new();
    let mut heading = None;
    for el in doc.select(&elements) {
        let tag = el.value().name();
        if matches!(tag, "li" | "pre") && el.select(&nested).next().is_some() {
            continue;
        }
        let parents = || el.ancestors().filter_map(ElementRef::wrap);
        if parents().any(|e| matches!(e.value().name(), "aside" | "button" | "tr" | "figcaption")) {
            continue;
        }
        let mut text = String::new();
        append(el, &mut text);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            continue;
        }
        if tag.starts_with('h') {
            section = text;
            heading = el.attr("id");
            continue;
        }
        let anchor = el
            .attr("id")
            .or_else(|| parents().find_map(|p| p.attr("id")))
            .or(heading);
        let kind = if el.value().classes().any(|x| x == "bib")
            || anchor.is_some_and(|x| x.starts_with("cite."))
            || matches!(
                section.to_ascii_lowercase().as_str(),
                "references" | "bibliography"
            ) {
            Kind::Reference
        } else {
            match tag {
                "tr" | "caption" => Kind::Table,
                "figcaption" => Kind::Figure,
                _ => Kind::Body,
            }
        };
        blocks.push(Block {
            text,
            anchor: anchor.map(String::from),
            section: section.clone(),
            kind,
            page: None,
            evidence: None,
        })
    }
    blocks
}

#[derive(Deserialize)]
struct Entry {
    title: String,
    page: usize,
}
#[derive(Deserialize)]
struct Pages {
    toc: Vec<Entry>,
    text: Vec<String>,
}

fn pages(raw: &str) -> Result<Vec<Block>> {
    let Pages { toc, text } = serde_json::from_str(raw)?;
    let refs = regex::Regex::new(r"(?i)\b(?:References|Bibliography)\s+\[1\]")?;
    let hyphen = regex::Regex::new(r"([a-z])-\r?\n([a-z])")?;
    let mut blocks = Vec::new();
    let mut bibliography = false;
    let mut section = "";
    for (index, raw) in text.into_iter().enumerate() {
        let page = index + 1;
        for entry in toc.iter().filter(|e| e.page == page) {
            section = &entry.title;
            bibliography = matches!(
                section.to_ascii_lowercase().as_str(),
                "references" | "bibliography"
            );
        }
        let text = hyphen
            .replace_all(&raw, "$1$2")
            .split("\n\n")
            .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n\n");
        let mut push = |text: &str, kind| {
            if !text.trim().is_empty() {
                let label = match kind {
                    Kind::Reference => "References",
                    Kind::Contents => "Contents",
                    _ => section,
                };
                blocks.push(Block {
                    text: text.trim().to_owned(),
                    kind,
                    section: label.into(),
                    page: Some(page),
                    anchor: None,
                    evidence: None,
                })
            }
        };
        if text.starts_with("Contents\n") || text.contains(". . . . . . . . . .") {
            push(&text, Kind::Contents)
        } else if let Some(r) = refs.find(&text) {
            push(&text[..r.start()], Kind::Body);
            push(&text[r.start()..], Kind::Reference);
            bibliography = true
        } else {
            push(
                &text,
                if bibliography {
                    Kind::Reference
                } else {
                    Kind::Body
                },
            )
        }
    }
    Ok(blocks)
}
