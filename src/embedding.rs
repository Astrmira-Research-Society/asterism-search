//! Opt-in embeddings. API credentials and URLs never enter the published index.
use crate::collection::hash;
use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::{env, fs, path::Path};

pub struct Embedder {
    client: Client,
    url: String,
    token: Option<String>,
    model: String,
}

#[derive(Deserialize)]
struct Response {
    data: Vec<Row>,
}
#[derive(Deserialize)]
struct Row {
    index: usize,
    embedding: Vec<f32>,
}

impl Embedder {
    pub fn from_env() -> Result<Self> {
        let url = env::var("ASTERISM_EMBED_URL")
            .context("Set ASTERISM_EMBED_URL to the embeddings endpoint")?;
        let model = env::var("ASTERISM_EMBED_MODEL").context("Set ASTERISM_EMBED_MODEL")?;
        Ok(Self {
            client: Client::builder().build()?,
            url,
            model,
            token: env::var("ASTERISM_EMBED_KEY").ok(),
        })
    }

    pub(crate) fn identity(&self) -> String {
        hash(format!("{}\n{}", self.url, self.model).as_bytes())
    }

    fn request(&self, input: &[&str]) -> Result<Vec<Vec<f32>>> {
        let mut req = self.client.post(&self.url);
        if let Some(token) = &self.token {
            req = req.bearer_auth(token)
        }
        let mut resp: Response = req
            .json(&serde_json::json!({"model":self.model,"input":input}))
            .send()
            .map_err(|e| e.without_url())?
            .error_for_status()
            .map_err(|e| e.without_url())?
            .json()?;
        ensure!(
            resp.data.len() == input.len(),
            "Incomplete embedding response"
        );
        resp.data.sort_by_key(|r| r.index);
        let dim = resp.data[0].embedding.len();
        for (i, r) in resp.data.iter().enumerate() {
            ensure!(
                i == r.index
                    && r.embedding.len() == dim
                    && r.embedding.iter().any(|f| *f != 0.0)
                    && r.embedding.iter().all(|f| f.is_finite()),
                "Invalid embedding response"
            );
        }
        Ok(resp.data.into_iter().map(|r| r.embedding).collect())
    }

    pub(crate) fn query(&self, input: &str) -> Result<Vec<f32>> {
        Ok(self.request(&[input])?.remove(0))
    }

    pub(crate) fn documents(&self, dir: &Path, inputs: &[String]) -> Result<Vec<Vec<f32>>> {
        let mut result = vec![vec![]; inputs.len()];
        let mut missing = vec![];
        for (i, text) in inputs.iter().enumerate() {
            let path = dir.join(hash(text.as_bytes()));
            if path.try_exists()? {
                result[i] = serde_json::from_slice(&fs::read(path)?)?
            } else {
                missing.push((i, text.as_str(), path))
            }
        }
        // Batching only affects transport. Completed batches survive an interrupted build.
        for batch in missing.chunks(16) {
            let rows = self.request(&batch.iter().map(|r| r.1).collect::<Vec<_>>())?;
            for ((i, _, path), vector) in batch.iter().zip(rows) {
                crate::store::write_atomic(path, &serde_json::to_vec(&vector)?)?;
                result[*i] = vector;
            }
        }
        Ok(result)
    }
}
