use crate::{Block, Collection, Coverage, Embedder, Kind, Paper, Work, collection::hash};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use triviumdb::{
    Database,
    database::Config,
    document::{DocumentBlock, DocumentNode, DocumentWrite},
};

#[derive(Serialize, Deserialize)]
struct Manifest {
    #[serde(default)]
    examples: Vec<[String; 2]>,
    name: String,
    zh: String,
    generation: String,
    revisions: Vec<String>,
    dim: usize,
    embedding: Option<String>,
}

pub struct Library {
    pub(crate) db: Database<f32>,
    pub(crate) papers: Vec<Paper>,
    pub(crate) embedder: Option<Embedder>,
    root: PathBuf,
    manifest: Manifest,
}

#[derive(Serialize)]
pub struct Info<'a> {
    pub examples: &'a [[String; 2]],
    pub name: &'a str,
    pub zh: &'a str,
    pub generation: &'a str,
    pub semantic: bool,
    pub works: usize,
    pub typeset: usize,
    pub pdf: usize,
    pub abstracts: usize,
    pub passages: usize,
}

#[derive(Serialize)]
pub struct Passage {
    pub id: String,
    pub revision: String,
    pub work: Work,
    pub url: String,
    pub block: Block,
    pub before: Option<Block>,
    pub after: Option<Block>,
    pub current: bool,
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("Missing directory")?)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

fn as_path(path: &Path) -> Result<&str> {
    path.to_str().context("Expected a UTF-8 database path")
}

fn frozen(root: &Path, revision: &str) -> Result<Paper> {
    let bytes = fs::read(root.join("snapshots").join(revision))?;
    ensure!(hash(&bytes) == revision, "Snapshot integrity check failed");
    Ok(serde_json::from_slice(&bytes)?)
}

impl Paper {
    // Zero denotes the abstract. Body positions are one-based within an immutable record.
    pub(crate) fn block(&self, n: usize) -> Option<Block> {
        if n == 0 {
            return (!self.work.summary.is_empty()).then(|| Block {
                text: self.work.summary.clone(),
                kind: Kind::Abstract,
                ..Default::default()
            });
        }
        self.blocks.get(n - 1).cloned()
    }
}

impl Library {
    /// Build into a fresh generation. Existing readers keep their original index.
    pub fn publish(
        root: &Path,
        mut collection: Collection,
        embedder: Option<Embedder>,
    ) -> Result<Self> {
        collection.validate()?;
        collection.papers.sort_by(|a, b| {
            b.work
                .date
                .cmp(&a.work.date)
                .then_with(|| b.work.id.cmp(&a.work.id))
        });
        let snapshots = root.join("snapshots");
        fs::create_dir_all(&snapshots)?;
        let stage = tempfile::Builder::new().prefix("gen-").tempdir_in(root)?;
        let generation = stage
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let path = stage.path().join("papers.tdb");
        let embedding = embedder.as_ref().map(Embedder::identity);
        let cache = root
            .join("vectors")
            .join(embedding.as_deref().unwrap_or_default());
        if embedding.is_some() {
            fs::create_dir_all(&cache)?
        }
        let mut db = None;
        let mut dim = 0;
        let mut revisions = Vec::new();
        let mut next_id = 1u64;
        for p in &collection.papers {
            let raw = serde_json::to_vec(p)?;
            let revision = hash(&raw);
            let file = snapshots.join(&revision);
            if !file.try_exists()? || hash(&fs::read(&file)?) != revision {
                write_atomic(&file, &raw)?
            }
            let w = &p.work;
            let mut content = String::new();
            let mut parts = Vec::new();
            let mut inputs = vec![w.title.clone()];
            let mut add = |index: usize, kind: &str, section: &str, text: &str| {
                let start = content.len();
                if !section.is_empty() {
                    content.push_str(section);
                    content.push('\n')
                }
                content.push_str(text);
                parts.push((index, kind.to_owned(), start, content.len()));
                if embedder.is_some() {
                    inputs.push(format!("{}\n{}", w.title, &content[start..]))
                }
                content.push('\n');
            };
            if !w.summary.is_empty() {
                add(0, "abstract", "", &w.summary)
            }
            for (i, b) in p.blocks.iter().enumerate() {
                add(
                    i + 1,
                    match b.kind {
                        Kind::Reference => "reference",
                        Kind::Contents => "contents",
                        Kind::Editorial => "editorial",
                        _ => "body",
                    },
                    &b.section,
                    &b.text,
                )
            }
            if content.is_empty() {
                content = w.title.clone()
            }
            let vectors = match &embedder {
                Some(provider) => provider
                    .documents(&cache, &inputs)
                    .with_context(|| format!("Embedding {}", w.id))?,
                // The document API requires a vector even when using the lexical index only.
                None => vec![vec![1.0]; parts.len() + 1],
            };
            if db.is_none() {
                dim = vectors[0].len();
                db = Some(Database::<f32>::open_with_config(
                    as_path(&path)?,
                    Config {
                        dim,
                        auto_build_quiver: false,
                        ..Default::default()
                    },
                )?);
            }
            ensure!(
                vectors.iter().all(|v| v.len() == dim),
                "Embedding dimension changed"
            );
            let mut nodes = vectors.into_iter().map(|vector| {
                let id = next_id;
                next_id += 1;
                DocumentNode {
                    id,
                    vector,
                    payload: serde_json::Value::Null,
                }
            });
            let root = nodes.next().unwrap();
            let blocks = parts
                .into_iter()
                .zip(nodes)
                .map(|((i, kind, start_byte, end_byte), node)| DocumentBlock {
                    key: i.to_string(),
                    kind,
                    parent: None,
                    start_byte,
                    end_byte,
                    node: Some(node),
                })
                .collect();
            let doc = DocumentWrite {
                source_id: w.id.clone(),
                source_revision: revision.clone(),
                parser_id: "asterism-blocks".into(),
                content,
                root,
                blocks,
            };
            db.as_mut()
                .unwrap()
                .put_document(doc, None)
                .with_context(|| format!("Indexing {}", w.id))?;
            revisions.push(revision);
        }
        let mut writer = db.context("No documents")?;
        writer.publish_generation_manifest(&generation)?;
        writer.close()?;
        drop(writer);
        let manifest = Manifest {
            name: collection.name,
            zh: collection.zh,
            examples: collection.examples,
            generation,
            revisions,
            dim,
            embedding,
        };
        let bytes = serde_json::to_vec(&manifest)?;
        let library = Self::load(root, manifest, embedder)?;
        let _ = stage.keep();
        write_atomic(&root.join("current.json"), &bytes)?;
        Ok(library)
    }

    pub fn open(root: &Path, embedder: Option<Embedder>) -> Result<Self> {
        let bytes = fs::read(root.join("current.json"))
            .context("No published index. Run asterism index first")?;
        Self::load(root, serde_json::from_slice(&bytes)?, embedder)
    }

    fn load(root: &Path, manifest: Manifest, embedder: Option<Embedder>) -> Result<Self> {
        if let Some(e) = &embedder {
            ensure!(
                manifest.embedding.as_ref() == Some(&e.identity()),
                "Index was built without this embedding model. Omit --embed or reindex."
            );
        }
        let path = root.join(&manifest.generation).join("papers.tdb");
        let db = Database::open_immutable(as_path(&path)?, manifest.dim)?;
        let papers = manifest
            .revisions
            .iter()
            .map(|r| frozen(root, r))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            db,
            papers,
            root: root.to_owned(),
            manifest,
            embedder,
        })
    }

    pub fn info(&self) -> Info<'_> {
        let count = |c| {
            self.papers
                .iter()
                .filter(|p| p.work.text_source == c)
                .count()
        };
        Info {
            name: &self.manifest.name,
            zh: &self.manifest.zh,
            examples: &self.manifest.examples,
            generation: &self.manifest.generation,
            works: self.papers.len(),
            semantic: self.embedder.is_some(),
            typeset: count(Coverage::Typeset),
            pdf: count(Coverage::PdfExtraction),
            abstracts: count(Coverage::AbstractOnly),
            passages: self.papers.iter().map(|p| p.blocks.len()).sum(),
        }
    }

    pub fn work(&self, id: &str) -> Option<&Work> {
        self.papers
            .iter()
            .find(|p| p.work.id == id)
            .map(|p| &p.work)
    }

    pub(crate) fn revision(&self, i: usize) -> &str {
        &self.manifest.revisions[i]
    }

    /// Resolve against archived bytes, even if this work has since been revised.
    pub fn resolve(&self, id: &str) -> Result<Option<Passage>> {
        let Some((revision, n)) = id.split_once('-') else {
            return Ok(None);
        };
        let Ok(n) = n.parse::<usize>() else {
            return Ok(None);
        };
        if revision.len() != 64
            || !revision
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            || !self.root.join("snapshots").join(revision).try_exists()?
        {
            return Ok(None);
        }
        let p = frozen(&self.root, revision)?;
        if self.work(&p.work.id).is_none() {
            return Ok(None);
        }
        let Some(block) = p.block(n) else {
            return Ok(None);
        };
        let adjacent = |j| {
            p.block(j).filter(|b| {
                n > 0 && b.kind == block.kind && b.section == block.section && b.page == block.page
            })
        };
        Ok(Some(Passage {
            id: id.into(),
            revision: revision.into(),
            before: n.checked_sub(1).and_then(adjacent),
            after: adjacent(n + 1),
            current: self.manifest.revisions.iter().any(|r| r == revision),
            url: block.url(&p.work),
            work: p.work,
            block,
        }))
    }
}
