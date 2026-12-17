# ⁂ Asterism

An open-source scholarly search engine for full-text retrieval, verifiable citations, and AI agents.

[Astrmira Research Society](https://astrmira.org/en/) · [简体中文](README.zh-CN.md)

**Development preview** · Build from source. The Rust library, CLI, read-only HTTP service and bilingual standalone site share one search implementation.

## Run locally

Use stable Rust with Cargo and a native C/C++ build toolchain. On Windows use a Visual Studio Developer PowerShell with the Windows SDK available.

```sh
cargo build --release --locked
cargo run --release --locked -- index examples/excerpt.json
cargo run --release --locked -- search ordinary_binary_three_reduction
cargo run --release --locked -- serve
```

Visit [localhost:7310](http://127.0.0.1:7310/). The included sample is one paragraph. Put your own records in the [collection format](docs/usage.md#collections) or point `index` at a built research society checkout. Use `--index-dir` for separate collections.

[Using the engine and API](docs/usage.md) · [Sample collection](examples/excerpt.json) · [Design notes in Chinese](docs/design.md)

## From a question to a passage

Suppose you want to check which Lean theorem states the reduction in *The Post Correspondence Problem Is Undecidable with Three Pairs*. Finding the paper is the first step. The answer is in [Formal verification](https://astrmira.org/papers/25297734/#formal-verification), where the authors distinguish `ordinary_binary_three_reduction` from the undecidability statement `ordinary_binary_three`.

Asterism returns that passage with its section, [version DOI](https://doi.org/10.5281/zenodo.25297734), a source link and a revision-bound citation. Rebuilding an index in the same directory preserves earlier transcriptions for works still in the collection.

## What works today

- **Find papers.** Search titles, authors, DOIs and text. Chinese title pairs and English terms work locally. Cross-language semantic retrieval uses an optional embedding service.
- **Locate evidence.** Group results by work and show matching passages in context. Bibliography and contents matches are labeled. Verify attribution in the paper.
- **Keep citations verifiable.** Bind each passage to a source revision and a section, page, or text range.
- **Share the same results.** Serve readers and software clients through a read-only search interface.

The [Astrmira research library](https://astrmira.org/papers/) is the first reference collection. Asterism is a separate project designed for use with other collections.

## License

The software is licensed under [Apache 2.0](LICENSE). The [sample](examples/excerpt.json) reproduces a paragraph by Xu Cao and Wenxuan Xiao from [Formal verification](https://astrmira.org/papers/25297734/#para-117) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), with markup removed and spaces normalized. Papers and other indexed materials retain their respective licenses. [Bundled assets](docs/usage.md#assets) retain their own licenses.
