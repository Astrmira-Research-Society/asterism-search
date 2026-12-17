//! Scholarly search and citation resolution.
//!
//! ```no_run
//! use asterism::{Collection, Library, Query};
//! use std::path::Path;
//!
//! let collection = Collection::read(Path::new("examples/excerpt.json"))?;
//! let library = Library::publish(Path::new("indexes/demo"), collection, None)?;
//! let results = library.search(&Query {
//!     q: "ordinary_binary_three_reduction".into(),
//!     ..Default::default()
//! })?;
//! if let Some(id) = results.items.iter().flat_map(|r| &r.hits).next()
//!     && let Some(passage) = library.resolve(id)? {
//!     println!("{}\n{}", passage.block.text, passage.url);
//! }
//! # Ok::<(),anyhow::Error>(())
//! ```
mod astrmira;
mod collection;
mod embedding;
mod search;
mod store;
pub use collection::*;
pub use embedding::Embedder;
pub use search::{Found, Literal, Mode, Preview, Query, Results, Scope};
pub use store::{Info, Library, Passage};
