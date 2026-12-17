# ⁂ Asterism

An open-source scholarly search engine for full-text retrieval, verifiable citations, and AI agents.

[Astrmira Research Society](https://astrmira.org/en/) · [简体中文](README.zh-CN.md)

**Project status** — Design and prototyping. This repository has no installable release or hosted API yet.

## From a question to a passage

Suppose you want to check which Lean theorem states the reduction in *The Post Correspondence Problem Is Undecidable with Three Pairs*. Finding the paper is the first step. The answer is in [Formal verification](https://astrmira.org/papers/25297734/#formal-verification), where the authors distinguish `ordinary_binary_three_reduction` from the undecidability statement `ordinary_binary_three`.

Asterism aims to return that passage with its section, [version DOI](https://doi.org/10.5281/zenodo.25297734), and a link back to the source. A reader should be able to check the surrounding argument, even after a newer version appears.

## Initial scope

- **Find papers.** Search by title, author, DOI, or a question in another language.
- **Locate evidence.** Combine exact phrase matching with semantic retrieval. Group passages by paper and distinguish the authors’ own results from cited work.
- **Keep citations verifiable.** Bind each passage to a source revision and a section, page, or text range.
- **Share the same results.** Serve readers and software clients through a read-only search interface.

The [Astrmira research library](https://astrmira.org/papers/) is the first reference collection. Asterism is a separate project designed for use with other collections.

## License

The software is licensed under [Apache 2.0](LICENSE). Papers and other indexed materials retain their respective licenses.
