use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const EMBEDDED_DEFAULT_SVG: &[u8] = include_bytes!("../assets/svg/default.svg");
const PREVIEW_CODES: &[u16] = &[403, 404, 410, 500, 502, 503, 504];

const FONT_CANDIDATES: &[(&str, &str, &str)] = &[
    ("zelda.woff2", "font/woff2", "woff2"),
    ("zelda.ttf", "font/ttf", "truetype"),
    ("zelda.otf", "font/otf", "opentype"),
];

#[derive(Clone)]
pub struct ErrorPagesState {
    svg_dir: PathBuf,
    font_css: String,
    embedded_default_svg_b64: String,
}

impl ErrorPagesState {
    pub fn new(svg_dir: PathBuf, fonts_dir: &Path) -> Self {
        Self {
            font_css: load_optional_font_css(fonts_dir),
            svg_dir,
            embedded_default_svg_b64: BASE64.encode(EMBEDDED_DEFAULT_SVG),
        }
    }
}

enum ResolvedSvg {
    Custom { name: String, bytes: Vec<u8> },
    Embedded,
}

fn status_info(status_code: u16) -> (&'static str, &'static str) {
    match status_code {
        400 => (
            "Requête invalide",
            "Le serveur n'a pas compris cette incantation.",
        ),
        401 => (
            "Accès protégé",
            "Une clé ou une authentification est requise pour entrer.",
        ),
        403 => (
            "Accès interdit",
            "Ce sanctuaire est scellé. Vous n'avez pas la permission d'entrer.",
        ),
        404 => (
            "Page introuvable",
            "Ce lien s'est perdu dans les Bois Perdus d'Hyrule.",
        ),
        405 => (
            "Méthode non autorisée",
            "Cette action n'est pas permise sur ce chemin.",
        ),
        408 => (
            "Délai dépassé",
            "L'écho de la requête s'est éteint avant toute réponse.",
        ),
        410 => (
            "Ressource disparue",
            "Cette relique n'existe plus dans ce royaume.",
        ),
        429 => (
            "Trop de requêtes",
            "Doucement aventurier, reprenez votre souffle quelques instants.",
        ),
        500 => (
            "Erreur interne",
            "Une faille inattendue s'est ouverte côté serveur.",
        ),
        502 => (
            "Passerelle invalide",
            "Le service en arrière-plan n'a pas répondu correctement.",
        ),
        503 => (
            "Service indisponible",
            "Ce service se repose au feu de camp pour le moment.",
        ),
        504 => (
            "Délai de passerelle dépassé",
            "Le service distant a mis trop de temps à répondre.",
        ),
        code if (400..=499).contains(&code) => {
            ("Erreur client", "Ce lien semble cassé ou inaccessible.")
        }
        _ => ("Erreur serveur", "Un problème est survenu côté serveur."),
    }
}

fn parse_error_code(raw: &str) -> Option<u16> {
    let trimmed = raw.strip_suffix(".html").unwrap_or(raw);
    if trimmed.len() != 3 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let code: u16 = trimmed.parse().ok()?;
    if (400..=599).contains(&code) {
        Some(code)
    } else {
        None
    }
}

fn resolve_svg_entry(svg_dir: &Path, status_code: u16) -> ResolvedSvg {
    if !svg_dir.is_dir() {
        return ResolvedSvg::Embedded;
    }

    let exact = format!("{status_code}.svg");
    let family = format!("{}xx.svg", status_code / 100);
    let candidates = [exact.as_str(), family.as_str(), "default.svg"];

    for filename in candidates {
        let candidate = svg_dir.join(filename);
        if candidate.is_file() {
            if let Ok(bytes) = fs::read(&candidate) {
                return ResolvedSvg::Custom {
                    name: filename.to_string(),
                    bytes,
                };
            }
        }
    }

    ResolvedSvg::Embedded
}

fn resolve_svg_b64(state: &ErrorPagesState, status_code: u16) -> String {
    match resolve_svg_entry(&state.svg_dir, status_code) {
        ResolvedSvg::Custom { bytes, .. } => BASE64.encode(bytes),
        ResolvedSvg::Embedded => state.embedded_default_svg_b64.clone(),
    }
}

async fn resolve_svg_b64_async(state: Arc<ErrorPagesState>, status_code: u16) -> String {
    let fallback = Arc::clone(&state);
    let task = tokio::task::spawn_blocking(move || resolve_svg_b64(&state, status_code));
    match task.await {
        Ok(encoded) => encoded,
        Err(_) => fallback.embedded_default_svg_b64.clone(),
    }
}

fn load_optional_font_css(fonts_dir: &Path) -> String {
    if !fonts_dir.is_dir() {
        return String::new();
    }
    for (filename, mime_type, font_format) in FONT_CANDIDATES {
        let candidate = fonts_dir.join(filename);
        if candidate.is_file() {
            if let Ok(bytes) = fs::read(&candidate) {
                let encoded = BASE64.encode(bytes);
                return format!(
                    "@font-face {{ font-family: 'ZeldaCustom'; \
                     src: url('data:{mime_type};base64,{encoded}') format('{font_format}'); \
                     font-weight: 400 700; font-style: normal; font-display: swap; }}"
                );
            }
        }
    }
    String::new()
}

fn wants_json(accept: &str) -> bool {
    let lowered = accept.to_ascii_lowercase();
    lowered.contains("application/json")
        && !lowered.contains("text/html")
        && !lowered.contains("*/*")
}

fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            _ => out.push(ch),
        }
    }
    out
}

fn base_styles(font_css: &str) -> String {
    format!(
        r#"
    {font_css}
    :root {{
      --bg-deep: #07100d;
      --bg-mid: #0f1f1a;
      --gold-light: #fff6c2;
      --gold-mid: #e6c255;
      --gold-dark: #b58624;
      --text-muted: #b8c4bc;
      --border-gold: rgba(230, 194, 85, 0.35);
    }}
    * {{
      box-sizing: border-box;
      margin: 0;
      padding: 0;
    }}
    html, body {{
      min-height: 100%;
      background:
        radial-gradient(circle at 50% 34%, rgba(230, 194, 85, 0.11) 0%, transparent 48%),
        radial-gradient(circle at 50% 100%, rgba(20, 74, 52, 0.28) 0%, transparent 60%),
        linear-gradient(180deg, var(--bg-deep) 0%, var(--bg-mid) 52%, var(--bg-deep) 100%);
      color: #f3eed9;
      font-family: 'Palatino Linotype', 'Book Antiqua', Georgia, serif;
      -webkit-font-smoothing: antialiased;
    }}
    body {{
      min-height: 100dvh;
      display: flex;
      align-items: center;
      justify-content: center;
      padding: clamp(1.25rem, 3vw, 2.5rem);
      overflow-x: hidden;
    }}
    .scene {{
      width: 100%;
      max-width: 860px;
      display: flex;
      flex-direction: column;
      align-items: center;
      text-align: center;
      gap: clamp(0.85rem, 2.2vh, 1.5rem);
      position: relative;
    }}
    .hero-wrap {{
      width: 100%;
      display: flex;
      align-items: center;
      justify-content: center;
    }}
    .hero-svg {{
      display: block;
      width: min(86vw, 720px);
      max-height: 55vh;
      height: auto;
      object-fit: contain;
      filter: drop-shadow(0 18px 40px rgba(0, 0, 0, 0.55));
    }}
    .headline {{
      font-family: 'ZeldaCustom', 'Cinzel Decorative', 'Trajan Pro', 'Palatino Linotype', 'Book Antiqua', Georgia, serif;
      font-size: clamp(2rem, 6vw, 4.25rem);
      font-weight: 700;
      font-variant-caps: small-caps;
      letter-spacing: 0.08em;
      line-height: 1.1;
      background: linear-gradient(180deg, var(--gold-light) 0%, var(--gold-mid) 55%, var(--gold-dark) 100%);
      -webkit-background-clip: text;
      background-clip: text;
      color: transparent;
      filter: drop-shadow(0 0 18px rgba(230, 194, 85, 0.35)) drop-shadow(0 4px 10px rgba(0, 0, 0, 0.75));
      text-wrap: balance;
    }}
    .divider {{
      display: flex;
      align-items: center;
      justify-content: center;
      gap: 0.85rem;
      width: min(360px, 75vw);
      color: var(--gold-mid);
      opacity: 0.8;
    }}
    .divider::before,
    .divider::after {{
      content: "";
      flex: 1;
      height: 1px;
      background: linear-gradient(90deg, transparent, var(--border-gold), transparent);
    }}
    .status-pill {{
      display: inline-flex;
      align-items: center;
      gap: 0.5rem;
      padding: 0.42rem 1.1rem;
      border-radius: 999px;
      border: 1px solid var(--border-gold);
      background: rgba(7, 16, 13, 0.72);
      color: var(--gold-light);
      font-size: clamp(0.85rem, 1.8vw, 0.98rem);
      letter-spacing: 0.06em;
    }}
    .status-code {{
      color: var(--gold-mid);
      font-weight: 700;
    }}
    .description {{
      max-width: 52ch;
      color: var(--text-muted);
      font-size: clamp(0.95rem, 2vw, 1.05rem);
      line-height: 1.5;
    }}
    .actions {{
      display: flex;
      flex-wrap: wrap;
      justify-content: center;
      gap: 0.75rem;
      margin-top: 0.25rem;
    }}
    .btn {{
      appearance: none;
      border: 1px solid var(--border-gold);
      background: rgba(15, 31, 26, 0.75);
      color: var(--gold-light);
      padding: 0.55rem 1.25rem;
      border-radius: 999px;
      font-family: inherit;
      font-size: 0.9rem;
      letter-spacing: 0.05em;
      cursor: pointer;
      text-decoration: none;
      transition: background 180ms ease, border-color 180ms ease, transform 180ms ease;
    }}
    .btn:hover {{
      background: rgba(230, 194, 85, 0.14);
      border-color: rgba(230, 194, 85, 0.7);
      transform: translateY(-1px);
    }}
    .btn:focus-visible {{
      outline: 2px solid var(--gold-mid);
      outline-offset: 2px;
    }}
    "#
    )
}

fn render_error_html_with_b64(status_code: u16, svg_b64: &str, font_css: &str) -> String {
    let (title, description) = status_info(status_code);
    let escaped_title = html_escape(title);
    let escaped_desc = html_escape(description);
    let styles = base_styles(font_css);

    format!(
        r#"<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="robots" content="noindex, nofollow">
  <title>{status_code} — This Link is dead</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cinzel+Decorative:wght@700&display=swap">
  <style>{styles}</style>
</head>
<body>
  <main class="scene" role="main">
    <div class="hero-wrap">
      <img
        class="hero-svg"
        src="data:image/svg+xml;base64,{svg_b64}"
        alt="This Link is dead ({status_code} — {escaped_title})"
      >
    </div>
    <h1 class="headline">This Link is dead</h1>
    <div class="divider" aria-hidden="true">
      <svg width="24" height="21" viewBox="0 0 24 21" fill="currentColor" aria-hidden="true">
        <polygon points="12,0 6.5,9.5 17.5,9.5"/>
        <polygon points="6,10.5 0.5,20 11.5,20"/>
        <polygon points="18,10.5 12.5,20 23.5,20"/>
      </svg>
    </div>
    <div class="status-pill">
      <span class="status-code">{status_code}</span>
      <span aria-hidden="true">—</span>
      <span>{escaped_title}</span>
    </div>
    <p class="description">{escaped_desc}</p>
    <div class="actions">
      <button type="button" class="btn" onclick="if (history.length > 1) {{ history.back(); }} else {{ location.href = '/'; }}">Retour</button>
      <button type="button" class="btn" onclick="location.reload()">Réessayer</button>
    </div>
  </main>
</body>
</html>
"#
    )
}

fn render_preview_index(state: &ErrorPagesState) -> String {
    let mut rows = String::new();
    for &code in PREVIEW_CODES {
        let (title, _) = status_info(code);
        let matched = match resolve_svg_entry(&state.svg_dir, code) {
            ResolvedSvg::Custom { name, .. } => name,
            ResolvedSvg::Embedded => "embedded-default.svg".to_string(),
        };
        let escaped_title = html_escape(title);
        let escaped_matched = html_escape(&matched);
        rows.push_str(&format!(
            r#"<li><a class="preview-link" href="/preview/{code}"><span class="status-code">{code}</span><span>{escaped_title}</span><span class="svg-match">{escaped_matched}</span></a></li>"#
        ));
    }
    let escaped_dir = html_escape(&state.svg_dir.display().to_string());
    let styles = format!(
        r#"{base}
    .preview-list {{
      list-style: none;
      width: min(560px, 92vw);
      display: grid;
      gap: 0.6rem;
      margin-top: 0.5rem;
    }}
    .preview-link {{
      display: grid;
      grid-template-columns: 3.5rem 1fr auto;
      align-items: center;
      gap: 1rem;
      text-align: left;
      padding: 0.7rem 1.1rem;
      border-radius: 12px;
      border: 1px solid var(--border-gold);
      background: rgba(7, 16, 13, 0.72);
      color: #f3eed9;
      text-decoration: none;
      transition: background 180ms ease, border-color 180ms ease;
    }}
    .preview-link:hover {{
      background: rgba(230, 194, 85, 0.12);
      border-color: rgba(230, 194, 85, 0.7);
    }}
    .svg-match {{
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 0.8rem;
      color: var(--text-muted);
    }}"#,
        base = base_styles(&state.font_css)
    );

    format!(
        r#"<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Prévisualisation — Pages d'erreur Traefik</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Cinzel+Decorative:wght@700&display=swap">
  <style>{styles}</style>
</head>
<body>
  <main class="scene">
    <h1 class="headline">This Link is dead</h1>
    <p class="description">Prévisualisation des codes HTTP et du fichier SVG associé dans <code>{escaped_dir}</code>.</p>
    <ul class="preview-list">
      {rows}
    </ul>
  </main>
</body>
</html>
"#
    )
}

fn response_with_headers(
    http_status: StatusCode,
    content_type: &'static str,
    body: String,
) -> Response {
    (
        http_status,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response()
}

async fn build_error_response(
    state: Arc<ErrorPagesState>,
    error_code: u16,
    http_status: StatusCode,
    headers: &HeaderMap,
) -> Response {
    let accept = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if wants_json(accept) {
        let (title, _) = status_info(error_code);
        let payload = format!(
            r#"{{"status":{error_code},"title":"{}","message":"This Link is dead"}}"#,
            json_escape(title)
        );
        return response_with_headers(http_status, "application/json; charset=utf-8", payload);
    }

    let font_css = state.font_css.clone();
    let svg_b64 = resolve_svg_b64_async(state, error_code).await;
    let html = render_error_html_with_b64(error_code, &svg_b64, &font_css);
    response_with_headers(http_status, "text/html; charset=utf-8", html)
}

pub async fn error_response(
    state: Arc<ErrorPagesState>,
    raw_code: &str,
    headers: &HeaderMap,
) -> Response {
    match parse_error_code(raw_code) {
        // Return 200 OK so Traefik's errors middleware preserves the original status code.
        Some(code) => build_error_response(state, code, StatusCode::OK, headers).await,
        None => build_error_response(state, 404, StatusCode::NOT_FOUND, headers).await,
    }
}

pub async fn preview_index_response(state: Arc<ErrorPagesState>) -> Response {
    let fallback = Arc::clone(&state);
    let task = tokio::task::spawn_blocking(move || render_preview_index(&state));
    let html = match task.await {
        Ok(html) => html,
        Err(_) => render_preview_index(&fallback),
    };
    response_with_headers(StatusCode::OK, "text/html; charset=utf-8", html)
}

pub async fn preview_response(state: Arc<ErrorPagesState>, raw_code: &str) -> Response {
    let font_css = state.font_css.clone();
    match parse_error_code(raw_code) {
        Some(code) => {
            let svg_b64 = resolve_svg_b64_async(state, code).await;
            let html = render_error_html_with_b64(code, &svg_b64, &font_css);
            response_with_headers(StatusCode::OK, "text/html; charset=utf-8", html)
        }
        None => {
            let svg_b64 = resolve_svg_b64_async(state, 404).await;
            let html = render_error_html_with_b64(404, &svg_b64, &font_css);
            response_with_headers(StatusCode::NOT_FOUND, "text/html; charset=utf-8", html)
        }
    }
}

pub async fn catchall_response(state: Arc<ErrorPagesState>, headers: &HeaderMap) -> Response {
    build_error_response(state, 404, StatusCode::NOT_FOUND, headers).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = env::temp_dir().join(format!("server-assets-error-{label}-{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn parses_error_codes() {
        assert_eq!(parse_error_code("404"), Some(404));
        assert_eq!(parse_error_code("502.html"), Some(502));
        assert_eq!(parse_error_code("400"), Some(400));
        assert_eq!(parse_error_code("599"), Some(599));
        assert_eq!(parse_error_code("200"), None);
        assert_eq!(parse_error_code("399"), None);
        assert_eq!(parse_error_code("600"), None);
        assert_eq!(parse_error_code("abc"), None);
        assert_eq!(parse_error_code("4040"), None);
    }

    #[test]
    fn detects_json_accept_header() {
        assert!(wants_json("application/json"));
        assert!(!wants_json("text/html,application/json"));
        assert!(!wants_json("application/json, */*;q=0.8"));
        assert!(!wants_json("text/html"));
    }

    #[test]
    fn escapes_html_and_json() {
        assert_eq!(
            html_escape("<a href=\"x\">'y' & z</a>"),
            "&lt;a href=&quot;x&quot;&gt;&#x27;y&#x27; &amp; z&lt;/a&gt;"
        );
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
    }

    #[test]
    fn resolves_svg_priority_and_embedded_fallback() {
        let dir = unique_temp_dir("svg-priority");
        assert!(matches!(
            resolve_svg_entry(&dir, 502),
            ResolvedSvg::Embedded
        ));

        fs::write(dir.join("default.svg"), b"<svg>default</svg>").expect("write default");
        fs::write(dir.join("4xx.svg"), b"<svg>4xx</svg>").expect("write 4xx");
        fs::write(dir.join("404.svg"), b"<svg>404</svg>").expect("write 404");

        match resolve_svg_entry(&dir, 404) {
            ResolvedSvg::Custom { name, bytes } => {
                assert_eq!(name, "404.svg");
                assert_eq!(bytes, b"<svg>404</svg>");
            }
            ResolvedSvg::Embedded => panic!("expected 404.svg"),
        }
        match resolve_svg_entry(&dir, 403) {
            ResolvedSvg::Custom { name, .. } => assert_eq!(name, "4xx.svg"),
            ResolvedSvg::Embedded => panic!("expected 4xx.svg"),
        }
        match resolve_svg_entry(&dir, 502) {
            ResolvedSvg::Custom { name, .. } => assert_eq!(name, "default.svg"),
            ResolvedSvg::Embedded => panic!("expected default.svg"),
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn renders_html_with_embedded_svg() {
        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"/>";
        let encoded = BASE64.encode(svg);
        let html = render_error_html_with_b64(404, &encoded, "");
        assert!(html.contains("This Link is dead"));
        assert!(html.contains(&format!("data:image/svg+xml;base64,{encoded}")));
    }
}
