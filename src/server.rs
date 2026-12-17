use asterism::{Library, Passage, Query, Results};
use axum::{
    Json, Router,
    extract::{Path, Query as Params, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use serde_json::json;
use std::{net::SocketAddr, sync::Arc};

type App = Arc<Library>;

pub fn serve(library: Library, bind: SocketAddr, api_only: bool) -> anyhow::Result<()> {
    let app = router(Arc::new(library), api_only);
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async move {
        let listener = tokio::net::TcpListener::bind(bind).await?;
        eprintln!("Asterism ⁂ http://{}/", listener.local_addr()?);
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await?;
        Ok(())
    })
}

fn router(state: App, api_only: bool) -> Router {
    let mut routes = Router::new()
        .route("/api/info", get(info))
        .route("/api/search", get(search))
        .route("/api/works/{id}", get(work))
        .route("/api/passages/{id}", get(passage))
        .route("/api/citations/{id}", get(passage))
        .route("/cite/{id}", get(citation));
    if !api_only {
        routes = routes.route(
            "/",
            get(|| async { Html(include_str!("../web/index.html")) }),
        );
    }
    macro_rules! asset {
        ($url:literal,$mime:literal) => {
            routes = routes.route(
                $url,
                get(|| async {
                    (
                        [(header::CONTENT_TYPE, $mime)],
                        include_bytes!(concat!("../web", $url)).as_slice(),
                    )
                }),
            );
        };
    }
    if !api_only {
        asset!("/app.js", "text/javascript; charset=utf-8");
        asset!("/plate.js", "text/javascript; charset=utf-8");
        asset!("/style.css", "text/css; charset=utf-8");
    }
    asset!("/citation.js", "text/javascript; charset=utf-8");
    asset!("/assets/katex.min.js", "text/javascript; charset=utf-8");
    asset!("/assets/zh-serif.woff2", "font/woff2");
    asset!("/assets/zh-sans.woff2", "font/woff2");
    asset!("/assets/inter.woff2", "font/woff2");
    asset!("/assets/newsreader.woff2", "font/woff2");
    asset!("/assets/newsreader-italic.woff2", "font/woff2");
    asset!("/assets/noto-LICENSE.txt", "text/plain; charset=utf-8");
    asset!("/assets/inter-LICENSE.txt", "text/plain; charset=utf-8");
    asset!(
        "/assets/newsreader-LICENSE.txt",
        "text/plain; charset=utf-8"
    );
    asset!("/assets/katex-LICENSE.txt", "text/plain; charset=utf-8");
    routes
        .layer(axum::middleware::map_response(
            |mut res: Response| async move {
                res.headers_mut()
                    .append(header::VARY, header::HeaderValue::from_static("Accept"));
                res
            },
        ))
        .with_state(state)
}

fn error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({"error":message}))).into_response()
}

fn markdown(text: String) -> Response {
    (
        [(header::CONTENT_TYPE, "text/markdown; charset=utf-8")],
        text,
    )
        .into_response()
}

fn wants_markdown(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT)
        .and_then(|s| s.to_str().ok())
        .is_some_and(|v| v.split([',', ';']).next() == Some("text/markdown"))
}

async fn info(State(lib): State<App>) -> Response {
    Json(lib.info()).into_response()
}

async fn work(State(lib): State<App>, Path(id): Path<String>) -> Response {
    match lib.work(&id) {
        Some(w) => Json(w).into_response(),
        None => error(StatusCode::NOT_FOUND, "Unknown work"),
    }
}

fn results_md(results: &Results) -> String {
    let mut out = format!(
        "# {} results · {} direct matches · {}\n\n",
        results.total, results.literal_count, results.retrieval
    );
    for item in &results.items {
        let w = item.work;
        out.push_str(&format!(
            "## [{}]({})\n\n{} · {} · {} · {}\n\n",
            w.title,
            w.url,
            w.authors.join(", "),
            w.date,
            w.doi,
            item.matched
        ));
        if let Some(b) = &item.preview {
            let page = b.page.map(|n| format!(" · p. {n}")).unwrap_or_default();
            if let Some(url) = &b.evidence {
                out.push_str(&format!(
                    "Editorial result · {}{page}\n\n{}\n\n[Result]({}) · [Original PDF]({url}) · [Snapshot]({})\n\n",
                    b.section, b.excerpt, b.url, b.permalink
                ));
                continue;
            }
            out.push_str(&format!(
                "{}{} · {:?}\n\n> {}\n\n[Source]({}) · [Evidence]({})\n\n",
                b.section,
                page,
                b.kind,
                b.excerpt.replace('\n', "\n> "),
                b.url,
                b.permalink
            ));
        }
    }
    out
}

async fn search(
    State(lib): State<App>,
    Params(query): Params<Query>,
    headers: HeaderMap,
) -> Response {
    if query.limit == 0 {
        return error(StatusCode::BAD_REQUEST, "Page size must be positive");
    }
    tokio::task::spawn_blocking(move || match lib.search(&query) {
        Ok(items) if wants_markdown(&headers) => markdown(results_md(&items)),
        Ok(items) => Json(items).into_response(),
        Err(e) => {
            eprintln!("Search failed: {e:#}");
            error(StatusCode::UNPROCESSABLE_ENTITY, "Unable to run this query")
        }
    })
    .await
    .unwrap_or_else(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Search interrupted"))
}

async fn resolve(lib: App, id: String) -> Result<Passage, Response> {
    match tokio::task::spawn_blocking(move || lib.resolve(&id)).await {
        Ok(Ok(Some(hit))) => Ok(hit),
        Ok(Ok(None)) => Err(error(
            StatusCode::NOT_FOUND,
            "Unknown or unavailable citation",
        )),
        _ => Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Unable to verify the archived record",
        )),
    }
}

async fn passage(State(lib): State<App>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    let hit = match resolve(lib, id).await {
        Ok(p) => p,
        Err(e) => return e,
    };
    if wants_markdown(&headers) {
        let version = hit
            .work
            .versions
            .first()
            .map(|v| format!(" · v{}", v.version))
            .unwrap_or_default();
        let page = hit
            .block
            .page
            .map(|n| format!(" · p. {n}"))
            .unwrap_or_default();
        let status = if hit.current {
            ""
        } else {
            "Archived revision · "
        };
        if let Some(url) = &hit.block.evidence {
            return markdown(format!(
                "# {}\n\n{status}Editorial result{page} · {}\n\n## {}\n\n{}\n\n[Result]({}) · [Original PDF]({url}) · [Snapshot](/cite/{})\n\nSHA-256 {}\n",
                hit.work.title,
                hit.work.doi,
                hit.block.section,
                hit.block.text,
                hit.url,
                hit.id,
                hit.revision
            ));
        }
        return markdown(format!(
            "# {}\n\n{status}{} · {}{version} · {} · {:?}{page}\n\n{}\n\n> {}\n\n[Source]({}) · [Snapshot](/cite/{}) · {}\n\nSHA-256 {}\n",
            hit.work.title,
            hit.work.authors.join(", "),
            hit.work.date,
            hit.work.doi,
            hit.block.kind,
            hit.block.section,
            hit.block.text.replace('\n', "\n> "),
            hit.url,
            hit.id,
            hit.work.license,
            hit.revision
        ));
    }
    Json(hit).into_response()
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// A stable, server-rendered page for crawlers and clients without JavaScript.
async fn citation(State(lib): State<App>, Path(id): Path<String>) -> Response {
    let p = match resolve(lib, id).await {
        Ok(p) => p,
        Err(e) => return e,
    };
    let w = &p.work;
    let title = escape(&w.title);
    let note = if p.current {
        ""
    } else {
        "Archived revision · "
    };
    let version = w
        .versions
        .first()
        .map(|v| format!(" · v{}", escape(&v.version)))
        .unwrap_or_default();
    let page = p
        .block
        .page
        .map(|v| format!(" · p. {v}"))
        .unwrap_or_default();
    let context = |b: Option<&asterism::Block>| {
        b.map(|b| format!("<p>{}</p>", escape(&b.text)))
            .unwrap_or_default()
    };
    let css = include_str!("../web/citation.css");
    let text = escape(&p.block.text);
    let (body, link_label) = if let Some(url) = &p.block.evidence {
        (
            format!(
                "<small>Editorial summary · Astrmira Research Society</small><p>{text}</p><a href=\"{}\">Original PDF page ↗</a>",
                escape(url)
            ),
            "View result",
        )
    } else {
        (
            format!("<blockquote>{text}</blockquote>"),
            "Original source",
        )
    };
    let license = if w.license == "cc-by-4.0" {
        r#"<a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>"#.to_string()
    } else {
        escape(&w.license)
    };
    Html(format!(
        r#"<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} · Asterism</title>
<style>{css}</style>
<header>⁂ Asterism <small>{note}{:?}{page}</small></header>
<main><h1>{title}</h1><small>{} · {}{version} · {}</small><hr>
<h2>{}</h2>{}{body}{}<hr>
<footer><a href="{}">{link_label} ↗</a><span>Paper · {license}</span><a href="/api/citations/{}">JSON</a></footer>
<p class="digest">Snapshot · SHA-256 {}</p></main>
<script src="/assets/katex.min.js"></script><script src="/citation.js"></script></html>"#,
        p.block.kind,
        escape(&w.authors.join(", ")),
        escape(&w.date),
        escape(&w.doi),
        escape(&p.block.section),
        context(p.before.as_ref()),
        context(p.after.as_ref()),
        escape(&p.url),
        escape(&p.id),
        p.revision
    ))
    .into_response()
}
