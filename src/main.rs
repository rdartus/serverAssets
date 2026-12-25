mod datetime;
mod ephemeris;
mod error_pages;
mod icon;
mod palette;
mod scene;
mod ship;

use axum::body::Body;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use datetime::parse_utc_datetime;
use ephemeris::{
    moon_illumination, moon_phase_label, moon_position_and_phase, solar_position, PARIS_LAT,
    PARIS_LON,
};
use error_pages::ErrorPagesState;
use icon::render_icon_svg;
use scene::render_scene_svg;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::net::IpAddr;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::signal;

const DEFAULT_HTTP_BOW_OFFSET_X: f64 = -60.0;
const DEFAULT_CLI_BOW_OFFSET_X: f64 = 0.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ServiceMode {
    All,
    Assets,
    Error,
}

impl ServiceMode {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" => Ok(Self::All),
            "assets" => Ok(Self::Assets),
            "error" => Ok(Self::Error),
            other => Err(format!(
                "Invalid service value: {other} (expected all, assets, or error)"
            )),
        }
    }

    fn includes_assets(self) -> bool {
        matches!(self, Self::All | Self::Assets)
    }

    fn includes_error(self) -> bool {
        matches!(self, Self::All | Self::Error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GenerateMode {
    All,
    Icon,
    Scene,
}

#[derive(Debug, Clone)]
struct Config {
    service: ServiceMode,
    generate: bool,
    host: IpAddr,
    port: u16,
    ship_x: f64,
    bow_offset_x: Option<f64>,
    svg_dir: PathBuf,
    fonts_dir: PathBuf,
    datetime: Option<String>,
    moon_phase: Option<f64>,
    out_dir: PathBuf,
    mode: GenerateMode,
    icon_name: String,
    scene_name: String,
}

fn parse_finite_f64(raw: &str, label: &str) -> Result<f64, String> {
    let val = raw
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("Invalid {label} parameter"))?;
    if !val.is_finite() {
        return Err(format!("Invalid {label} parameter"));
    }
    Ok(val)
}

impl Config {
    fn from_env_and_args() -> Result<Self, String> {
        let mut service = match env::var("SERVICE") {
            Ok(val) if !val.trim().is_empty() => ServiceMode::parse(&val)?,
            _ => ServiceMode::All,
        };

        let host: IpAddr = match env::var("HOST") {
            Ok(val) if !val.trim().is_empty() => val
                .trim()
                .parse()
                .map_err(|_| format!("Invalid HOST value: {val}"))?,
            _ => IpAddr::from([0, 0, 0, 0]),
        };
        let mut host = host;

        let mut port: u16 = match env::var("PORT") {
            Ok(val) if !val.trim().is_empty() => val
                .trim()
                .parse()
                .map_err(|_| format!("Invalid PORT value: {val}"))?,
            _ => 8080,
        };

        let mut ship_x: f64 = match env::var("SHIP_X") {
            Ok(val) if !val.trim().is_empty() => parse_finite_f64(&val, "SHIP_X").unwrap_or(960.0),
            _ => 960.0,
        };

        let mut bow_offset_x: Option<f64> = match env::var("BOW_OFFSET_X") {
            Ok(val) if !val.trim().is_empty() => Some(parse_finite_f64(&val, "BOW_OFFSET_X")?),
            _ => None,
        };

        let mut svg_dir = env::var_os("SVG_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/app/svg"));

        let mut fonts_dir = env::var_os("FONTS_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/app/fonts"));

        let mut serve_explicit = false;
        let mut generate_explicit = false;
        let mut datetime: Option<String> = None;
        let mut moon_phase: Option<f64> = None;
        let mut out_dir = PathBuf::from("generated");
        let mut mode = GenerateMode::All;
        let mut icon_name = "pirate-icon.svg".to_string();
        let mut scene_name = "pirate-scene.svg".to_string();

        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--service" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--service requires a value".to_string())?;
                    service = ServiceMode::parse(&val)?;
                }
                "--serve" => {
                    serve_explicit = true;
                }
                "--generate" => {
                    generate_explicit = true;
                }
                "--host" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--host requires a value".to_string())?;
                    host = val
                        .parse()
                        .map_err(|_| format!("Invalid --host value: {val}"))?;
                }
                "--port" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--port requires a value".to_string())?;
                    port = val
                        .parse()
                        .map_err(|_| format!("Invalid --port value: {val}"))?;
                }
                "--ship-x" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--ship-x requires a value".to_string())?;
                    ship_x = parse_finite_f64(&val, "--ship-x")?;
                }
                "--bow-offset-x" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--bow-offset-x requires a value".to_string())?;
                    bow_offset_x = Some(parse_finite_f64(&val, "--bow-offset-x")?);
                }
                "--svg-dir" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--svg-dir requires a value".to_string())?;
                    svg_dir = PathBuf::from(val);
                }
                "--fonts-dir" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--fonts-dir requires a value".to_string())?;
                    fonts_dir = PathBuf::from(val);
                }
                "--datetime" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--datetime requires a value".to_string())?;
                    datetime = Some(val);
                }
                "--moon-phase" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--moon-phase requires a value".to_string())?;
                    moon_phase = Some(parse_finite_f64(&val, "--moon-phase")?);
                }
                "--out-dir" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--out-dir requires a value".to_string())?;
                    out_dir = PathBuf::from(val);
                    generate_explicit = true;
                }
                "--mode" => {
                    let val = args
                        .next()
                        .ok_or_else(|| "--mode requires a value".to_string())?;
                    mode = match val.as_str() {
                        "all" => GenerateMode::All,
                        "icon" => GenerateMode::Icon,
                        "scene" => GenerateMode::Scene,
                        other => return Err(format!("Invalid --mode value: {other}")),
                    };
                    generate_explicit = true;
                }
                "--icon-name" => {
                    icon_name = args
                        .next()
                        .ok_or_else(|| "--icon-name requires a value".to_string())?;
                }
                "--scene-name" => {
                    scene_name = args
                        .next()
                        .ok_or_else(|| "--scene-name requires a value".to_string())?;
                }
                other => return Err(format!("Unknown argument: {other}")),
            }
        }

        let generate = generate_explicit && !serve_explicit;
        if generate && !service.includes_assets() {
            return Err("--generate is not available when --service error is selected".to_string());
        }

        Ok(Self {
            service,
            generate,
            host,
            port,
            ship_x,
            bow_offset_x,
            svg_dir,
            fonts_dir,
            datetime,
            moon_phase,
            out_dir,
            mode,
            icon_name,
            scene_name,
        })
    }
}

#[derive(Clone)]
struct AppState {
    default_ship_x: f64,
    default_bow_offset_x: f64,
    error_pages: Option<Arc<ErrorPagesState>>,
}

#[derive(Debug)]
struct RenderQuery {
    dt_utc: datetime::UtcDateTime,
    ship_x: f64,
    moon_phase: Option<f64>,
    bow_offset_x: f64,
}

fn parse_render_query(
    params: &HashMap<String, String>,
    state: &AppState,
) -> Result<RenderQuery, String> {
    let dt_utc = parse_utc_datetime(params.get("datetime").map(String::as_str))
        .map_err(|_| "Invalid datetime parameter".to_string())?;

    let ship_x = match params.get("ship_x") {
        Some(raw) => parse_finite_f64(raw, "ship_x")?,
        None => state.default_ship_x,
    };

    let moon_phase = match params.get("moon_phase") {
        Some(raw) => Some(parse_finite_f64(raw, "moon_phase")?),
        None => None,
    };

    let bow_offset_x = match params.get("bow_offset_x") {
        Some(raw) => parse_finite_f64(raw, "bow_offset_x")?,
        None => state.default_bow_offset_x,
    };

    Ok(RenderQuery {
        dt_utc,
        ship_x,
        moon_phase,
        bow_offset_x,
    })
}

fn svg_response(body: impl Into<Body>) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (
                header::CACHE_CONTROL,
                "no-store, no-cache, must-revalidate, max-age=0",
            ),
            (header::PRAGMA, "no-cache"),
        ],
        body.into(),
    )
        .into_response()
}

fn bad_request(message: String) -> Response {
    (
        StatusCode::BAD_REQUEST,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!("{message}\n"),
    )
        .into_response()
}

async fn healthz() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        "ok\n",
    )
        .into_response()
}

async fn scene_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let q = match parse_render_query(&params, &state) {
        Ok(q) => q,
        Err(msg) => return bad_request(msg),
    };
    let svg = render_scene_svg(&q.dt_utc, q.ship_x, q.moon_phase, q.bow_offset_x);
    svg_response(svg)
}

async fn icon_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    if let Err(msg) = parse_render_query(&params, &state) {
        return bad_request(msg);
    }
    svg_response(render_icon_svg())
}

async fn error_handler(
    State(state): State<Arc<AppState>>,
    AxumPath(raw_code): AxumPath<String>,
    headers: HeaderMap,
) -> Response {
    let Some(error_pages) = state.error_pages.as_ref() else {
        return not_found_handler().await;
    };
    error_pages::error_response(Arc::clone(error_pages), &raw_code, &headers).await
}

async fn preview_index_handler(State(state): State<Arc<AppState>>) -> Response {
    let Some(error_pages) = state.error_pages.as_ref() else {
        return not_found_handler().await;
    };
    error_pages::preview_index_response(Arc::clone(error_pages)).await
}

async fn preview_handler(
    State(state): State<Arc<AppState>>,
    AxumPath(raw_code): AxumPath<String>,
) -> Response {
    let Some(error_pages) = state.error_pages.as_ref() else {
        return not_found_handler().await;
    };
    error_pages::preview_response(Arc::clone(error_pages), &raw_code).await
}

async fn error_catchall_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    let Some(error_pages) = state.error_pages.as_ref() else {
        return not_found_handler().await;
    };
    error_pages::catchall_response(Arc::clone(error_pages), &headers).await
}

async fn not_found_handler() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        "Not Found\n",
    )
        .into_response()
}

fn build_router(state: Arc<AppState>, service: ServiceMode) -> Router {
    let mut router = Router::new().route("/healthz", get(healthz));

    if service.includes_assets() {
        router = router
            .route("/pirate-assets/pirate-scene.svg", get(scene_handler))
            .route("/pirate-scene.svg", get(scene_handler))
            .route("/pirate-assets/pirate-icon.svg", get(icon_handler))
            .route("/pirate-icon.svg", get(icon_handler));
    }

    if service.includes_error() {
        router = router
            .route("/error/{code}", get(error_handler))
            .route("/preview", get(preview_index_handler))
            .route("/preview/", get(preview_index_handler))
            .route("/preview/{code}", get(preview_handler))
            .fallback(error_catchall_handler);
    } else {
        router = router.fallback(not_found_handler);
    }

    router.with_state(state)
}

fn atomic_write(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory {}: {e}", parent.display()))?;
        }
    }
    let tmp_name = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => format!("{name}.tmp"),
        None => return Err(format!("Invalid output path: {}", path.display())),
    };
    let tmp_path = path.with_file_name(tmp_name);
    fs::write(&tmp_path, content.as_bytes())
        .map_err(|e| format!("Failed to write {}: {e}", tmp_path.display()))?;
    fs::rename(&tmp_path, path).map_err(|e| {
        format!(
            "Failed to rename {} to {}: {e}",
            tmp_path.display(),
            path.display()
        )
    })
}

fn run_generate(config: &Config) -> Result<(), String> {
    let dt_utc = parse_utc_datetime(config.datetime.as_deref())?;
    let (alt, az) = solar_position(&dt_utc, PARIS_LAT, PARIS_LON);
    let (m_alt, m_az, m_phase) = moon_position_and_phase(&dt_utc, PARIS_LAT, PARIS_LON);
    let eff_phase = config
        .moon_phase
        .map(|p| p.rem_euclid(1.0))
        .unwrap_or(m_phase);
    let bow_offset = config.bow_offset_x.unwrap_or(DEFAULT_CLI_BOW_OFFSET_X);

    if matches!(config.mode, GenerateMode::All | GenerateMode::Icon) {
        atomic_write(&config.out_dir.join(&config.icon_name), render_icon_svg())?;
    }
    if matches!(config.mode, GenerateMode::All | GenerateMode::Scene) {
        let svg = render_scene_svg(&dt_utc, config.ship_x, config.moon_phase, bow_offset);
        atomic_write(&config.out_dir.join(&config.scene_name), &svg)?;
    }

    let mode_label = match config.mode {
        GenerateMode::All => "all",
        GenerateMode::Icon => "icon",
        GenerateMode::Scene => "scene",
    };
    println!(
        "Rendered ({mode_label}) for Paris @ {} -> solar alt={alt:.2}°, az={az:.2}° | lunar alt={m_alt:.2}°, az={m_az:.2}°, phase={eff_phase:.3} ({}, {:.0}%) -> {}",
        dt_utc.format_log_utc(),
        moon_phase_label(eff_phase),
        moon_illumination(eff_phase) * 100.0,
        config.out_dir.display()
    );
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}

#[tokio::main]
async fn main() {
    let config = match Config::from_env_and_args() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("[server-assets] Configuration error: {err}");
            std::process::exit(1);
        }
    };

    if config.generate {
        if let Err(err) = run_generate(&config) {
            eprintln!("[server-assets] Generation error: {err}");
            std::process::exit(1);
        }
        return;
    }

    let error_pages = if config.service.includes_error() {
        Some(Arc::new(ErrorPagesState::new(
            config.svg_dir.clone(),
            &config.fonts_dir,
        )))
    } else {
        None
    };

    let state = Arc::new(AppState {
        default_ship_x: config.ship_x,
        default_bow_offset_x: config.bow_offset_x.unwrap_or(DEFAULT_HTTP_BOW_OFFSET_X),
        error_pages,
    });

    let addr = SocketAddr::from((config.host, config.port));
    let listener = match TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(err) => {
            eprintln!("[server-assets] Failed to bind {addr}: {err}");
            std::process::exit(1);
        }
    };

    match config.service {
        ServiceMode::All => println!(
            "[server-assets] Listening on http://{addr} (service=all, ship_x={}, svg-dir={}, fonts-dir={})",
            state.default_ship_x,
            config.svg_dir.display(),
            config.fonts_dir.display()
        ),
        ServiceMode::Assets => println!(
            "Serving Paris solar/lunar pirate SVGs on http://{addr}/pirate-assets/ (service=assets, ship_x={})",
            state.default_ship_x
        ),
        ServiceMode::Error => println!(
            "[server-assets] Listening on http://{addr} (service=error, svg-dir={}, fonts-dir={})",
            config.svg_dir.display(),
            config.fonts_dir.display()
        ),
    }

    if let Err(err) = axum::serve(listener, build_router(state, config.service))
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        eprintln!("[server-assets] Server error: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ephemeris::moon_bright_limb_angle;
    use palette::{compute_palette, lerp_color, rgb_to_hex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpStream;

    #[test]
    fn parses_service_modes() {
        assert_eq!(ServiceMode::parse("all"), Ok(ServiceMode::All));
        assert_eq!(ServiceMode::parse("assets"), Ok(ServiceMode::Assets));
        assert_eq!(ServiceMode::parse("error"), Ok(ServiceMode::Error));
        assert_eq!(ServiceMode::parse("  ERROR "), Ok(ServiceMode::Error));
        assert!(ServiceMode::parse("unknown").is_err());

        assert!(ServiceMode::All.includes_assets());
        assert!(ServiceMode::All.includes_error());
        assert!(ServiceMode::Assets.includes_assets());
        assert!(!ServiceMode::Assets.includes_error());
        assert!(!ServiceMode::Error.includes_assets());
        assert!(ServiceMode::Error.includes_error());
    }

    #[test]
    fn parses_iso8601_datetimes() {
        let dt = parse_utc_datetime(Some("2026-12-24T01:28:00Z")).expect("valid Z");
        assert_eq!(dt.year, 2026);
        assert_eq!(dt.month, 12);
        assert_eq!(dt.day, 24);
        assert_eq!(dt.hour, 1);
        assert_eq!(dt.minute, 28);
        assert_eq!(dt.second, 0);

        let dt_off = parse_utc_datetime(Some("2026-06-21T13:51:00+02:00")).expect("valid offset");
        assert_eq!(dt_off.hour, 11);
        assert_eq!(dt_off.minute, 51);
        assert_eq!(dt_off.format_title_utc(), "2026-06-21 11:51 UTC");

        let dt_leap = parse_utc_datetime(Some("2024-02-29T00:00:00Z")).expect("leap day");
        assert_eq!(dt_leap.month, 2);
        assert_eq!(dt_leap.day, 29);

        assert!(parse_utc_datetime(Some("2026-02-29T00:00:00Z")).is_err());
        assert!(parse_utc_datetime(Some("not-a-date")).is_err());
        assert!(parse_utc_datetime(Some("2026-13-01T00:00:00Z")).is_err());
        assert!(parse_utc_datetime(Some("2026-01-01T25:00:00Z")).is_err());
    }

    #[test]
    fn ephemeris_sanity_for_paris() {
        let summer_noon = parse_utc_datetime(Some("2026-06-21T11:51:00Z")).expect("summer");
        let (alt_s, az_s) = solar_position(&summer_noon, PARIS_LAT, PARIS_LON);
        assert!(
            alt_s > 60.0 && alt_s < 66.0,
            "unexpected summer alt: {alt_s}"
        );
        assert!(az_s > 170.0 && az_s < 190.0, "unexpected summer az: {az_s}");

        let winter_night = parse_utc_datetime(Some("2026-12-17T22:45:00Z")).expect("winter");
        let (alt_w, _) = solar_position(&winter_night, PARIS_LAT, PARIS_LON);
        assert!(alt_w < -30.0, "unexpected winter night alt: {alt_w}");

        let (m_alt, m_az, m_phase) = moon_position_and_phase(&winter_night, PARIS_LAT, PARIS_LON);
        assert!((-90.0..=90.0).contains(&m_alt));
        assert!((0.0..360.0).contains(&m_az));
        assert!((0.0..1.0).contains(&m_phase));
        let angle = moon_bright_limb_angle(alt_w, 340.0, m_alt, m_az, m_phase);
        assert!(angle.is_finite());

        assert_eq!(moon_phase_label(0.0), "Nouvelle Lune");
        assert_eq!(moon_phase_label(0.25), "Premier quartier");
        assert_eq!(moon_phase_label(0.5), "Pleine Lune");
        assert_eq!(moon_phase_label(0.75), "Dernier quartier");
        assert_eq!(moon_phase_label(0.6), "Gibbeuse décroissante");
    }

    #[test]
    fn palette_interpolation_and_rounding() {
        assert_eq!(rgb_to_hex(127.5, 128.5, 255.4), "#8080ff");
        assert_eq!(lerp_color("#000000", "#ffffff", 0.5), "#808080");

        let night = compute_palette(-20.0);
        assert_eq!(night.sky_top, "#090c22");
        assert_eq!(night.lantern_opacity, 0.95);

        let day = compute_palette(50.0);
        assert_eq!(day.sky_top, "#2371cb");
        assert_eq!(day.lantern_opacity, 0.0);

        let mid = compute_palette(-9.0);
        assert_eq!(mid.lantern_opacity, 0.8);
    }

    #[test]
    fn renders_icon_and_scenes() {
        let icon = render_icon_svg();
        assert!(icon.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(icon.contains("viewBox=\"0 0 512 512\""));
        assert!(icon.contains("id=\"fox-bandana\""));

        let day_dt = parse_utc_datetime(Some("2026-06-21T11:51:00Z")).expect("day");
        let day_svg = render_scene_svg(&day_dt, 1180.0, None, -60.0);
        assert!(day_svg.contains("id=\"sun\""));
        assert!(day_svg.contains("translate(1180.0, 815.3)"));
        assert!(day_svg.contains("translate(-60.0, 0)"));
        assert!(!day_svg.contains("id=\"night-lanterns\""));
        assert!(day_svg.contains("<animate attributeName=\"d\" dur=\"1.65s\""));

        let night_dt = parse_utc_datetime(Some("2026-12-17T22:45:00Z")).expect("night");
        let night_svg = render_scene_svg(&night_dt, 960.0, Some(0.5), 0.0);
        assert!(night_svg.contains("id=\"moon\""));
        assert!(night_svg.contains("id=\"night-lanterns\""));
        assert!(night_svg.contains("id=\"night-lantern-halos-mid\""));
        assert!(night_svg.contains("Pleine Lune, 100%"));
    }

    async fn send_request(addr: SocketAddr, request: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.expect("connect");
        stream
            .write_all(request.as_bytes())
            .await
            .expect("write request");
        let mut buf = String::new();
        stream
            .read_to_string(&mut buf)
            .await
            .expect("read response");
        buf
    }

    fn test_state(include_error: bool) -> Arc<AppState> {
        let error_pages = if include_error {
            Some(Arc::new(ErrorPagesState::new(
                PathBuf::from("/nonexistent-svg-dir-for-test"),
                Path::new("/nonexistent-fonts-dir-for-test"),
            )))
        } else {
            None
        };
        Arc::new(AppState {
            default_ship_x: 1180.0,
            default_bow_offset_x: DEFAULT_HTTP_BOW_OFFSET_X,
            error_pages,
        })
    }

    #[tokio::test]
    async fn http_routes_work_in_assets_mode() {
        let state = test_state(false);
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, build_router(state, ServiceMode::Assets)).await;
        });

        let health = send_request(
            addr,
            "GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(health.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(health.ends_with("ok\n"));

        let icon = send_request(
            addr,
            "GET /pirate-assets/pirate-icon.svg HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(icon.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(icon.contains("image/svg+xml; charset=utf-8"));
        assert!(icon.contains("no-store, no-cache, must-revalidate, max-age=0"));
        assert!(icon.contains("Fox Favicon"));

        let icon_alias = send_request(
            addr,
            "GET /pirate-icon.svg HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(icon_alias.starts_with("HTTP/1.1 200 OK\r\n"));

        let scene = send_request(
            addr,
            "GET /pirate-assets/pirate-scene.svg?datetime=2026-12-17T22:45:00Z&moon_phase=0.5 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(scene.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(scene.contains("image/svg+xml; charset=utf-8"));
        assert!(scene.contains("translate(1180.0, 815.3)"));
        assert!(scene.contains("translate(-60.0, 0)"));
        assert!(scene.contains("Pleine Lune, 100%"));

        let head_scene = send_request(
            addr,
            "HEAD /pirate-scene.svg HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(head_scene.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(head_scene.contains("image/svg+xml; charset=utf-8"));

        let bad_dt = send_request(
            addr,
            "GET /pirate-assets/pirate-scene.svg?datetime=nope HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(bad_dt.starts_with("HTTP/1.1 400 Bad Request\r\n"));

        let bad_ship_x = send_request(
            addr,
            "GET /pirate-assets/pirate-scene.svg?ship_x=NaN HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(bad_ship_x.starts_with("HTTP/1.1 400 Bad Request\r\n"));

        let missing = send_request(
            addr,
            "GET /error/404 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(missing.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(missing.ends_with("Not Found\n"));

        server.abort();
    }

    #[tokio::test]
    async fn http_routes_work_in_error_mode() {
        let state = test_state(true);
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, build_router(state, ServiceMode::Error)).await;
        });

        let health = send_request(
            addr,
            "GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(health.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(health.ends_with("ok\n"));

        let err404 = send_request(
            addr,
            "GET /error/404 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(err404.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(err404.contains("This Link is dead"));
        assert!(err404.contains("data:image/svg+xml;base64,"));

        let err503_json = send_request(
            addr,
            "GET /error/503 HTTP/1.1\r\nHost: localhost\r\nAccept: application/json\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(err503_json.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(err503_json.contains("application/json"));
        assert!(err503_json.contains(r#""status":503"#));

        let preview = send_request(
            addr,
            "GET /preview HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(preview.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(preview.contains("/preview/404"));
        assert!(preview.contains("embedded-default.svg"));

        let assets_disabled = send_request(
            addr,
            "GET /pirate-assets/pirate-icon.svg HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(assets_disabled.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(assets_disabled.contains("This Link is dead"));

        server.abort();
    }

    #[tokio::test]
    async fn http_routes_work_in_all_mode() {
        let state = test_state(true);
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("local addr");
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, build_router(state, ServiceMode::All)).await;
        });

        let icon = send_request(
            addr,
            "GET /pirate-assets/pirate-icon.svg HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(icon.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(icon.contains("Fox Favicon"));

        let err502 = send_request(
            addr,
            "GET /error/502 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(err502.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(err502.contains("This Link is dead"));

        let catchall = send_request(
            addr,
            "GET /does-not-exist HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await;
        assert!(catchall.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(catchall.contains("This Link is dead"));

        server.abort();
    }
}
