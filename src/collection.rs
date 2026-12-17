//! Portable records. A passage addresses a block of a frozen transcription,
//! never a ranking position or a database node.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, path::Path};

pub(crate) fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Collection {
    pub name: String,
    #[serde(default)]
    pub zh: String,
    #[serde(default)]
    pub examples: Vec<[String; 2]>,
    pub papers: Vec<Paper>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Paper {
    #[serde(flatten)]
    pub work: Work,
    #[serde(default)]
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Work {
    pub id: String,
    pub title: String,
    pub zh: String,
    pub authors: Vec<String>,
    pub date: String,
    pub doi: String,
    pub concept_doi: Option<String>,
    pub alternate_dois: Vec<String>,
    pub versions: Vec<Version>,
    pub url: String,
    pub source_url: String,
    pub pdf: Option<String>,
    #[serde(rename = "abstract")]
    pub summary: String,
    pub keywords: Vec<String>,
    pub license: String,
    pub text_source: Coverage,
    pub source_sha256: Option<String>,
}

#[derive(Copy, Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Coverage {
    Typeset,
    PdfExtraction,
    #[default]
    AbstractOnly,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Version {
    pub title: String,
    pub date: String,
    pub version: String,
    pub doi: String,
    pub url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Block {
    pub text: String,
    #[serde(default)]
    pub section: String,
    #[serde(default)]
    pub anchor: Option<String>,
    #[serde(default)]
    pub page: Option<usize>,
    #[serde(default)]
    pub kind: Kind,
    /// Original evidence for an editorial entry, separate from the entry's own anchor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Body,
    Contents,
    Reference,
    Table,
    Figure,
    Abstract,
    Editorial,
}

impl Block {
    pub fn url(&self, work: &Work) -> String {
        if self.kind == Kind::Editorial
            && let Some(anchor) = &self.anchor
        {
            return format!("{}#{anchor}", work.url);
        }
        if let (Some(page), Some(pdf)) = (self.page, &work.pdf) {
            format!("{pdf}#page={page}")
        } else if let Some(anchor) = &self.anchor {
            format!("{}#{anchor}", work.url)
        } else {
            work.url.clone()
        }
    }
}

impl Collection {
    /// Read a portable JSON collection or an Astrmira site checkout with its build output.
    pub fn read(path: &Path) -> Result<Self> {
        if path.is_dir() {
            return crate::astrmira::read(path);
        }
        let file = fs::File::open(path).with_context(|| format!("Opening {}", path.display()))?;
        Ok(serde_json::from_reader(std::io::BufReader::new(file))?)
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.name.trim().is_empty() && !self.papers.is_empty(),
            "Empty collection"
        );
        let mut ids = HashSet::new();
        for paper in &self.papers {
            let w = &paper.work;
            ensure!(
                !w.id.trim().is_empty()
                    && !w.id.contains('/')
                    && !matches!(w.id.as_str(), "." | ".."),
                "Invalid local ID {:?}",
                w.id
            );
            ensure!(ids.insert(&w.id), "Duplicate ID {}", w.id);
            ensure!(
                !w.title.trim().is_empty() && !w.url.is_empty(),
                "Missing title or URL for {}",
                w.id
            );
            for url in [&w.url, &w.source_url]
                .into_iter()
                .chain(&w.pdf)
                .chain(w.versions.iter().map(|v| &v.url))
                .filter(|x| !x.is_empty())
            {
                ensure!(
                    reqwest::Url::parse(url)
                        .is_ok_and(|u| matches!(u.scheme(), "https" | "http") && u.has_host()),
                    "Expected HTTP(S) source URL for {}",
                    w.id
                );
            }
            ensure!(
                (w.text_source == Coverage::AbstractOnly)
                    == paper.blocks.iter().all(|b| b.kind == Kind::Editorial),
                "Coverage and body disagree for {}",
                w.id
            );
            for b in &paper.blocks {
                ensure!(
                    !b.text.trim().is_empty() && b.kind != Kind::Abstract && b.page != Some(0),
                    "Invalid block in {}",
                    w.id
                );
                if b.kind == Kind::Editorial {
                    ensure!(
                        b.anchor.as_ref().is_some_and(|s| !s.is_empty())
                            && b.evidence
                                .as_ref()
                                .is_some_and(|url| reqwest::Url::parse(url).is_ok_and(
                                    |u| matches!(u.scheme(), "https" | "http") && u.has_host()
                                )),
                        "Missing editorial permalink or source in {}",
                        w.id
                    );
                } else if w.text_source == Coverage::PdfExtraction {
                    ensure!(
                        w.pdf.as_deref().is_some_and(|s| !s.is_empty()) && b.page.is_some(),
                        "Missing PDF or page in {}",
                        w.id
                    )
                }
                ensure!(
                    b.evidence.is_none() || b.kind == Kind::Editorial,
                    "Only editorial blocks carry evidence links"
                );
            }
        }
        Ok(())
    }
}
