# Running Asterism

A single binary publishes an index, searches it and serves an optional website. It embeds the browser assets. The index and the collection are separate from the executable.

Build with `cargo build --locked --release`. In the commands below use `target/release/asterism` on Unix or `.\target\release\asterism.exe` on Windows if the executable is outside your PATH.

## Collections

Start with [the excerpt](../examples/excerpt.json). Its text is from Xu Cao and Wenxuan Xiao, [The Post Correspondence Problem Is Undecidable with Three Pairs](https://doi.org/10.5281/zenodo.25297734), CC BY 4.0. HTML was removed and whitespace normalized.

```sh
asterism --index-dir indexes/sample index examples/excerpt.json
asterism --index-dir indexes/sample search ordinary_binary_three_reduction
asterism --index-dir indexes/sample serve
```

The file is a JSON object with a collection `name` and a `papers` array. Optional `zh` and `examples` supply the Chinese collection title and pairs of sample queries in Chinese and English.

Each record has a stable local `id`, `title` and HTTP(S) `url`. Use an ID that fits one URL path segment. Include `authors` as a list of names, `date` as an ISO date, `doi`, `sourceUrl`, `license`, `keywords`, `abstract` and translated title `zh` where available. Put the indexed edition first in `versions`. List earlier titles, DOIs and source URLs after it. They help find the record and never substitute old text for the indexed edition.

| textSource | Contents |
| --- | --- |
| `typeset` | A nonempty array of `blocks`. Each has `text` and optionally `section` and `anchor`. The latter is a fragment ID without the leading hash. |
| `pdf-extraction` | Provide `pdf` and the one-based physical `page` on every block. |
| `abstract-only` | Metadata and an optional abstract. Omit `blocks`. This is the default coverage. |

Block kinds include `body` (default), `table`, `figure`, `contents` and `reference`. Use plain text. The web reader also recognizes TeX between ⟦ and ⟧. Only include material you can make available to readers. The service exposes imported text through its read routes.

### Importing the society library

The adapter reads a built checkout. It uses `dist/research/index.json` for metadata, `src/i18n/zh.json` for translated titles and `content/<id>/article.html` or `pages.json` for passages. It does not crawl the live site or parse binary PDFs. It checks the corpus-specific reuse license before extracting full text.

When the site publishes a result count, the adapter also reads the editorial entries in `dist/papers/<id>/metadata.json`. Each is searchable with `--scope results` or `?scope=results` and in all-fields search. The `editorial` kind distinguishes a society summary from a quotation. Its anchor addresses the summary and `evidence` links to the original page. The body scope excludes editorial entries. A record can carry editorial entries even if its paper coverage is abstract-only.

```sh
asterism index ../Astrmira-Research-Society
asterism search "149.86 ms"
asterism serve --bind 127.0.0.1:7310
```

To transfer a collection, run `asterism export ../Astrmira-Research-Society > library.json` in a UTF-8 shell. On the receiving host, run `asterism index library.json`. An export contains the current transcriptions. To retain historical citations, also preserve the `snapshots` directory.

## Retrieval

`auto` checks exact text first. Spaces are normalized and matching ignores case. Underscore identifiers use word boundaries. Quoting a phrase or choosing `exact` avoids term expansion. `related` adds candidates using English terms, Chinese title pairs and the configured embedding service. Identifiers and explicitly quoted phrases stay local. The author scope uses literal names.

A table of contents can contain the exact words of a heading. Body matches come first. References remain discoverable as labeled literal matches. Expanded body retrieval excludes contents and bibliography blocks. Classification depends on the structure supplied by the source. A paragraph may discuss another author's work.

```sh
asterism search "Navigable graphs and covering relaxations" --scope body
asterism search "磁化率" --scope title
asterism search "How many binary word pairs?" --mode related --limit 5
asterism cite <passage-id>
```

## Read-only HTTP

By default `serve` listens on `127.0.0.1:7310`. Use `serve --api-only` to omit the website and keep API routes and HTML citations. Search and passage responses default to JSON. Request `Accept: text/markdown` to read them as Markdown.

| GET | Response |
| --- | --- |
| `/api/info` | Collection, generation, coverage, examples and availability of semantic retrieval |
| `/api/search?q=ordinary_binary_three_reduction` | Grouped works, match type, passage IDs, first preview and pagination |
| `/api/works/25297734` | Bibliographic metadata and versions |
| `/api/passages/{id}` | Block, location, work, immediate context when available and archival status |
| `/api/citations/{id}` | The same verified record, suitable for citation clients |
| `/cite/{id}` | Directly readable HTML, including the archived text and original link |

Search accepts `scope=all|title|author|body`, `mode=auto|exact|related`, an optional `kind` equal to a coverage value, zero-based `offset` and positive `limit` (default 12). Omit `q` to browse newest first. For pagination pass back `next` as the offset and compare `generation` before combining pages.

Inspect `literal_count` and `items[].matched`. A related result indicates a possible source. For exact verification, read `items[].preview.literal` and use `hits[0]` to fetch the block. The half-open UTF-8 byte range is relative to the named field of that archived block. It must not be applied to the original PDF, HTML, Markdown or the shortened preview. The transcription may normalize spacing, repair PDF line breaks and encode math.

```sh
curl -G http://127.0.0.1:7310/api/search --data-urlencode 'q=149.86 ms' -H 'Accept: text/markdown'
```

## Optional remote embeddings

Without `--embed` the engine makes no model requests. To use an OpenAI-compatible embeddings endpoint set `ASTERISM_EMBED_URL` to the full embeddings URL, `ASTERISM_EMBED_MODEL` to the model name and `ASTERISM_EMBED_KEY` if it requires a bearer token. Keep credentials on the server.

```sh
asterism --embed index library.json
asterism --embed serve
```

The first command sends titles and imported text to the configured provider. It caches document vectors by endpoint, model and exact input under the index directory. Use a distinct model name or fresh cache if weights change behind an unchanged alias. A failed import leaves the active generation in place. Each block is sent as a unit, so prepare long blocks for the model's input window. A provider may truncate long text or reject it.

The second command enables remote queries during expanded retrieval. An unavailable or malformed vector response yields local results with `retrieval: "lexical-fallback"`. An index built with vectors also opens without `--embed` for local-only use. Review the provider's data handling and cost before enabling public semantic queries.

## Publication and retention

An index directory holds `current.json`, generation directories, content-addressed `snapshots` and optionally cached vectors. A new build publishes its pointer only after reopening the immutable TriviumDB generation and checking the record hashes. Restart the reader process to open that generation. An existing process continues to serve its captured generation.

A citation combines the SHA-256 of one archived JSON record and the position within that record. Zero represents its abstract. The same citation still resolves after an update as long as the snapshot remains available and the work ID is present. The response marks older revisions with `current: false`. Removing a work and reopening the service makes its citations unavailable. Deleting the corresponding stored files is a separate retention decision. Old generation directories remain in place for running readers. Keep the index directory private and back up the source collection and snapshots.

## Assets

The embedded [assets](../web/assets) include Inter, Newsreader, Noto Serif SC and Noto Sans SC under the SIL Open Font License, and KaTeX 0.18.10 under MIT. Their license files are distributed alongside them. The web UI loads fonts, scripts and graphics from the server itself.
