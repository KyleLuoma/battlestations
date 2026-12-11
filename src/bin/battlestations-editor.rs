use std::{fs, net::SocketAddr, path::PathBuf, sync::Arc};

use anyhow::{Context, Result, bail, ensure};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path as AxumPath, State},
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{
            AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_SECURITY_POLICY,
            CONTENT_TYPE, WWW_AUTHENTICATE, X_CONTENT_TYPE_OPTIONS,
        },
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tokio::net::TcpListener;
use zip::{ZipWriter, write::SimpleFileOptions};

#[path = "../ai.rs"]
mod ai;
#[path = "../ai_jobs.rs"]
mod ai_jobs;
#[path = "../config.rs"]
mod config;
#[path = "../config_repository.rs"]
mod config_repository;
#[path = "../domain.rs"]
mod domain;
#[path = "../midi_domain.rs"]
mod midi_domain;
#[cfg(unix)]
#[path = "../runtime_control.rs"]
mod runtime_control;
#[path = "../settings.rs"]
mod settings;
#[path = "../theme.rs"]
mod theme;

use config_repository::{ConfigDocument, ConfigRepository};

#[derive(RustEmbed)]
#[folder = "web/editor/"]
struct WebAssets;

#[derive(Clone)]
struct AppState {
    repository: Arc<ConfigRepository>,
    token: Arc<str>,
    ai_jobs: Option<ai_jobs::AiJobManager>,
    #[cfg(unix)]
    tui_control: PathBuf,
    #[cfg(unix)]
    tui_set_path: PathBuf,
}

#[derive(Debug, Deserialize)]
struct SaveRequest {
    expected_revision: Option<String>,
    document: ConfigDocument,
}

#[derive(Debug, Serialize)]
struct SaveResponse {
    #[serde(flatten)]
    saved: config_repository::SavedDocument,
    runtime: RuntimeReloadResponse,
}

#[derive(Clone, Debug, Serialize)]
struct RuntimeReloadResponse {
    available: bool,
    reloaded: bool,
    message: String,
    song: Option<usize>,
    page: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct ValidateRequest {
    path: String,
    document: ConfigDocument,
}

#[derive(Debug, Deserialize)]
struct DownloadRequest {
    paths: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RestoreRequest {
    path: String,
    backup_path: String,
    expected_revision: String,
}

#[derive(Debug, Deserialize)]
struct AiStartRequest {
    source: String,
    context: String,
}

#[derive(Debug, Serialize)]
struct AiStartResponse {
    id: String,
}

#[derive(Debug, Serialize)]
struct ValidationResponse {
    valid: bool,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let options = Options::parse()?;
    let repository = ConfigRepository::open(&options.config_root)?;
    repository
        .validate()
        .context("validating configuration at startup")?;
    let token = load_token(&options)?;
    ensure!(
        !token.trim().is_empty(),
        "editor authentication token must not be empty"
    );
    if !options.bind.ip().is_loopback() {
        eprintln!(
            "WARNING: editor is bound to {}. Use only on a trusted network or behind HTTPS.",
            options.bind
        );
    }

    let state = AppState {
        repository: Arc::new(repository),
        token: token.into(),
        ai_jobs: options.ai_config.map(ai_jobs::AiJobManager::new),
        #[cfg(unix)]
        tui_control: options.tui_control,
        #[cfg(unix)]
        tui_set_path: options
            .config_root
            .join("sets/set.yaml")
            .canonicalize()
            .context("resolving active set path for TUI reload")?,
    };
    let api = Router::new()
        .route("/catalog", get(catalog))
        .route("/documents/{*path}", get(load_document).put(save_document))
        .route("/validate", post(validate_document))
        .route("/downloads", post(download_documents))
        .route("/runtime/status", get(runtime_status))
        .route("/backups/{*path}", get(list_backups))
        .route("/restore", post(restore_backup))
        .route("/ai/jobs", post(start_ai_job))
        .route("/ai/jobs/{id}", get(get_ai_job).delete(cancel_ai_job))
        .fallback(api_not_found)
        .layer(middleware::from_fn_with_state(state.clone(), require_auth))
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024));
    let app = Router::new()
        .route("/api/health", get(health))
        .nest("/api", api)
        .fallback(static_asset)
        .with_state(state);

    let listener = TcpListener::bind(options.bind)
        .await
        .with_context(|| format!("binding editor service to {}", options.bind))?;
    eprintln!("Battlestations editor listening on http://{}", options.bind);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("serving editor")?;
    Ok(())
}

struct Options {
    config_root: PathBuf,
    bind: SocketAddr,
    token_file: Option<PathBuf>,
    ai_config: Option<PathBuf>,
    #[cfg(unix)]
    tui_control: PathBuf,
}

impl Options {
    fn parse() -> Result<Self> {
        let mut args = std::env::args_os().skip(1);
        let mut config_root = PathBuf::from("config");
        let mut bind = "127.0.0.1:8095".parse()?;
        let mut token_file = None;
        let mut ai_config = None;
        #[cfg(unix)]
        let mut tui_control = runtime_control::default_socket_path();
        while let Some(argument) = args.next() {
            match argument.to_str() {
                Some("--config-root") => {
                    config_root = args.next().context("missing --config-root value")?.into()
                }
                Some("--bind") => {
                    bind = args
                        .next()
                        .context("missing --bind value")?
                        .to_string_lossy()
                        .parse()
                        .context("invalid --bind socket address")?
                }
                Some("--token-file") => {
                    token_file = Some(args.next().context("missing --token-file value")?.into())
                }
                Some("--ai-config") => {
                    ai_config = Some(args.next().context("missing --ai-config value")?.into())
                }
                #[cfg(unix)]
                Some("--tui-control") => {
                    tui_control = args.next().context("missing --tui-control value")?.into()
                }
                Some("--help") | Some("-h") => {
                    println!(
                        "Usage: battlestations-editor [--config-root DIR] [--bind IP:PORT] [--token-file FILE] [--ai-config FILE] [--tui-control SOCKET]"
                    );
                    std::process::exit(0);
                }
                _ => bail!("unknown argument {:?}", argument),
            }
        }
        Ok(Self {
            config_root,
            bind,
            token_file,
            ai_config,
            #[cfg(unix)]
            tui_control,
        })
    }
}

fn load_token(options: &Options) -> Result<String> {
    if let Some(path) = &options.token_file {
        return fs::read_to_string(path)
            .with_context(|| format!("reading editor token from {}", path.display()))
            .map(|token| token.trim().to_owned());
    }
    std::env::var("BATTLESTATIONS_EDITOR_TOKEN")
        .context("set BATTLESTATIONS_EDITOR_TOKEN or provide --token-file")
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

async fn require_auth(
    State(state): State<AppState>,
    headers: HeaderMap,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    let supplied = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or("");
    if supplied
        .as_bytes()
        .ct_eq(state.token.as_bytes())
        .unwrap_u8()
        != 1
    {
        let mut response = api_error(StatusCode::UNAUTHORIZED, "missing or invalid bearer token");
        response
            .headers_mut()
            .insert(WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        return response;
    }
    next.run(request).await
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn catalog(
    State(state): State<AppState>,
) -> Result<Json<Vec<config_repository::CatalogEntry>>, ApiError> {
    Ok(Json(state.repository.catalog()?))
}

async fn load_document(
    State(state): State<AppState>,
    AxumPath(path): AxumPath<String>,
) -> Result<Json<config_repository::LoadedDocument>, ApiError> {
    Ok(Json(state.repository.load(&path)?))
}

async fn save_document(
    State(state): State<AppState>,
    AxumPath(path): AxumPath<String>,
    Json(request): Json<SaveRequest>,
) -> Result<Json<SaveResponse>, ApiError> {
    let result = state.repository.save(
        &path,
        request.expected_revision.as_deref(),
        &request.document,
    );
    let saved = result.map_err(|error| {
        if error
            .downcast_ref::<config_repository::RevisionConflict>()
            .is_some()
        {
            ApiError::Conflict(error)
        } else {
            ApiError::Internal(error)
        }
    })?;
    let runtime = request_runtime_reload(&state);
    Ok(Json(SaveResponse { saved, runtime }))
}

#[cfg(unix)]
fn request_runtime_reload(state: &AppState) -> RuntimeReloadResponse {
    match runtime_control::request(
        &state.tui_control,
        &runtime_control::ControlRequest::Reload {
            set_path: state.tui_set_path.display().to_string(),
        },
    ) {
        Ok(response) => RuntimeReloadResponse {
            available: true,
            reloaded: response.ok,
            message: response.message,
            song: response.song,
            page: response.page,
        },
        Err(error) => RuntimeReloadResponse {
            available: false,
            reloaded: false,
            message: format!("TUI is not available for live reload: {error:#}"),
            song: None,
            page: None,
        },
    }
}

#[cfg(not(unix))]
fn request_runtime_reload(_state: &AppState) -> RuntimeReloadResponse {
    RuntimeReloadResponse {
        available: false,
        reloaded: false,
        message: "Live TUI reload is not supported on this platform".into(),
        song: None,
        page: None,
    }
}

async fn runtime_status(State(state): State<AppState>) -> Json<RuntimeReloadResponse> {
    #[cfg(unix)]
    {
        let result =
            runtime_control::request(&state.tui_control, &runtime_control::ControlRequest::Status);
        return Json(match result {
            Ok(response) => RuntimeReloadResponse {
                available: true,
                reloaded: response.ok,
                message: response.message,
                song: response.song,
                page: response.page,
            },
            Err(error) => RuntimeReloadResponse {
                available: false,
                reloaded: false,
                message: format!("TUI is not available: {error:#}"),
                song: None,
                page: None,
            },
        });
    }

    #[cfg(not(unix))]
    Json(request_runtime_reload(&state))
}

async fn list_backups(
    State(state): State<AppState>,
    AxumPath(path): AxumPath<String>,
) -> Result<Json<Vec<config_repository::BackupEntry>>, ApiError> {
    Ok(Json(state.repository.backups(&path)?))
}

async fn restore_backup(
    State(state): State<AppState>,
    Json(request): Json<RestoreRequest>,
) -> Result<Json<SaveResponse>, ApiError> {
    let saved = state.repository.restore(
        &request.path,
        &request.backup_path,
        &request.expected_revision,
    )?;
    let runtime = request_runtime_reload(&state);
    Ok(Json(SaveResponse { saved, runtime }))
}

async fn validate_document(
    State(state): State<AppState>,
    Json(request): Json<ValidateRequest>,
) -> Result<Json<ValidationResponse>, ApiError> {
    state
        .repository
        .validate_candidate(&request.path, &request.document)?;
    Ok(Json(ValidationResponse { valid: true }))
}

async fn download_documents(
    State(state): State<AppState>,
    Json(request): Json<DownloadRequest>,
) -> Result<Response, ApiError> {
    if request.paths.is_empty() {
        return Err(ApiError::BadRequest(anyhow::anyhow!(
            "at least one document path is required"
        )));
    }
    if request.paths.len() > 100 {
        return Err(ApiError::BadRequest(anyhow::anyhow!(
            "at most 100 documents may be downloaded"
        )));
    }
    let downloads = state
        .repository
        .download_many(request.paths.iter().map(String::as_str))?;
    if downloads.len() == 1 {
        let download = &downloads[0];
        let mut response = download.contents.clone().into_response();
        response.headers_mut().insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/yaml; charset=utf-8"),
        );
        set_disposition(&mut response, &download.filename)?;
        return Ok(response);
    }

    let mut buffer = std::io::Cursor::new(Vec::new());
    {
        let mut archive = ZipWriter::new(&mut buffer);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for download in &downloads {
            archive.start_file(&download.path, options)?;
            std::io::Write::write_all(&mut archive, &download.contents)?;
        }
        archive.finish()?;
    }
    let mut response = buffer.into_inner().into_response();
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("application/zip"));
    set_disposition(&mut response, "battlestations-config.zip")?;
    Ok(response)
}

async fn start_ai_job(
    State(state): State<AppState>,
    Json(request): Json<AiStartRequest>,
) -> Result<(StatusCode, Json<AiStartResponse>), ApiError> {
    let manager = state
        .ai_jobs
        .as_ref()
        .ok_or_else(|| ApiError::ServiceUnavailable("AI assistant is not configured".into()))?;
    let id = manager.start(request.source, request.context)?;
    Ok((StatusCode::ACCEPTED, Json(AiStartResponse { id })))
}

async fn get_ai_job(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<ai_jobs::AiJobView>, ApiError> {
    let manager = state
        .ai_jobs
        .as_ref()
        .ok_or_else(|| ApiError::ServiceUnavailable("AI assistant is not configured".into()))?;
    manager
        .get(&id)
        .map(Json)
        .ok_or_else(|| ApiError::NotFound(anyhow::anyhow!("AI job {id:?} not found")))
}

async fn cancel_ai_job(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<StatusCode, ApiError> {
    let manager = state
        .ai_jobs
        .as_ref()
        .ok_or_else(|| ApiError::ServiceUnavailable("AI assistant is not configured".into()))?;
    manager.cancel(&id);
    Ok(StatusCode::NO_CONTENT)
}

fn set_disposition(response: &mut Response, filename: &str) -> Result<(), ApiError> {
    let filename = filename.replace(['"', '\r', '\n'], "_");
    response.headers_mut().insert(
        CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
            .map_err(|_| ApiError::BadRequest(anyhow::anyhow!("invalid download filename")))?,
    );
    Ok(())
}

async fn static_asset(uri: axum::http::Uri) -> Response {
    let requested = uri.path().trim_start_matches('/');
    let path = if requested.is_empty() {
        "index.html"
    } else {
        requested
    };
    let asset = WebAssets::get(path).or_else(|| WebAssets::get("index.html"));
    match asset {
        Some(file) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            let mut response = file.data.into_owned().into_response();
            response.headers_mut().insert(
                CONTENT_TYPE,
                HeaderValue::from_str(mime.as_ref())
                    .unwrap_or(HeaderValue::from_static("application/octet-stream")),
            );
            response
                .headers_mut()
                .insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            response.headers_mut().insert(
                CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(
                    "default-src 'self'; script-src 'self'; style-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
                ),
            );
            response
                .headers_mut()
                .insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
            response
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn api_not_found() -> Response {
    api_error(StatusCode::NOT_FOUND, "API endpoint not found")
}

#[derive(Debug)]
enum ApiError {
    Internal(anyhow::Error),
    BadRequest(anyhow::Error),
    Conflict(anyhow::Error),
    NotFound(anyhow::Error),
    ServiceUnavailable(String),
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self {
        Self::Internal(error)
    }
}

impl From<zip::result::ZipError> for ApiError {
    fn from(error: zip::result::ZipError) -> Self {
        Self::Internal(error.into())
    }
}

impl From<std::io::Error> for ApiError {
    fn from(error: std::io::Error) -> Self {
        Self::Internal(error.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::Internal(error) => {
                eprintln!("editor request failed: {error:#}");
                (StatusCode::UNPROCESSABLE_ENTITY, format!("{error:#}"))
            }
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, format!("{error:#}")),
            Self::Conflict(error) => (StatusCode::CONFLICT, format!("{error:#}")),
            Self::NotFound(error) => (StatusCode::NOT_FOUND, format!("{error:#}")),
            Self::ServiceUnavailable(error) => (StatusCode::SERVICE_UNAVAILABLE, error),
        };
        api_error(status, &error)
    }
}

fn api_error(status: StatusCode, error: &str) -> Response {
    (
        status,
        Json(ErrorResponse {
            error: error.to_owned(),
        }),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_assets_are_available() {
        assert!(WebAssets::get("index.html").is_some());
        assert!(WebAssets::get("app.js").is_some());
        assert!(WebAssets::get("lyric-model.js").is_some());
        assert!(WebAssets::get("styles.css").is_some());
    }
}
