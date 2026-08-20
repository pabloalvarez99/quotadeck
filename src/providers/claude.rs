//! Adaptador de Claude.
//!
//! Endpoints verificados contra la cuenta real durante el diseño:
//!   GET  https://api.anthropic.com/api/oauth/usage    → ventanas de uso
//!   GET  https://api.anthropic.com/api/oauth/profile  → email y plan
//!   POST https://api.anthropic.com/v1/oauth/token     → refresco de token
//!
//! `utilization` viene en 0..100, no en fracción: en la respuesta real
//! `five_hour.utilization` y `limits[].percent` coinciden exactamente.

use serde::Deserialize;

use super::{Http, ProviderError, ProviderResult, ProviderSnapshot, Request};
use crate::model::{UsageWindow, WindowKind};

const API: &str = "https://api.anthropic.com";
/// client_id público de Claude Code, el mismo que usa el CLI.
const CLIENT_ID: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";
const BETA: &str = "oauth-2025-04-20";
const USER_AGENT: &str = "quotadeck/0.1";

const FIVE_HOURS: i64 = 18_000;
const SEVEN_DAYS: i64 = 604_800;

// ---------------------------------------------------------------- credenciales

/// Forma del archivo del CLI: `~/.claude/.credentials.json`.
#[derive(Debug, Deserialize)]
struct CredentialsFile {
    #[serde(rename = "claudeAiOauth")]
    oauth: StoredCredentials,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StoredCredentials {
    #[serde(rename = "accessToken")]
    pub access_token: String,
    #[serde(rename = "refreshToken")]
    pub refresh_token: String,
    /// Epoch en milisegundos.
    #[serde(rename = "expiresAt")]
    pub expires_at: i64,
    #[serde(rename = "subscriptionType", default)]
    pub subscription_type: Option<String>,
}

impl StoredCredentials {
    /// Se considera vencido 60 s antes del vencimiento real, para no perder una
    /// carrera contra el reloj en medio de un poll.
    pub fn is_expired(&self, now_ms: i64) -> bool {
        self.expires_at <= now_ms + 60_000
    }
}

pub fn credentials_path() -> std::path::PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    home.join(".claude").join(".credentials.json")
}

/// Lee la credencial viva del CLI. Es la fuente de la cuenta espejo y del botón
/// «Importar cuenta activa».
pub fn read_cli_credentials() -> ProviderResult<StoredCredentials> {
    let path = credentials_path();
    let text = std::fs::read_to_string(&path).map_err(|err| ProviderError::Auth {
        message: format!("no se pudo leer {}: {err}", path.display()),
        remedy: Some("claude /login".into()),
    })?;
    let parsed: CredentialsFile = serde_json::from_str(&text).map_err(|err| ProviderError::Parse {
        message: format!("credenciales de Claude ilegibles: {err}"),
    })?;
    Ok(parsed.oauth)
}

#[derive(Debug, Deserialize)]
struct RefreshResponse {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: i64,
}

/// Canjea el refresh token por uno nuevo.
///
/// Ojo: el proveedor **rota** el refresh token. Por eso esto nunca debe correr
/// contra la cuenta espejo — rotarlo dejaría al CLI con un token muerto y te
/// desloguearía. La decisión de a quién refrescar es del llamador.
pub fn refresh(http: &dyn Http, refresh_token: &str, now_ms: i64) -> ProviderResult<StoredCredentials> {
    let body = serde_json::json!({
        "grant_type": "refresh_token",
        "refresh_token": refresh_token,
        "client_id": CLIENT_ID,
    })
    .to_string();

    let response = http
        .send(
            Request::post_json(format!("{API}/v1/oauth/token"), body)
                .header("anthropic-beta", BETA)
                .header("User-Agent", USER_AGENT),
        )
        .map_err(|message| ProviderError::Transport { message })?;

    if !response.is_success() {
        return Err(ProviderError::Auth {
            message: format!("refresco rechazado (HTTP {})", response.status),
            remedy: Some("claude /login".into()),
        });
    }

    let parsed: RefreshResponse =
        serde_json::from_str(&response.body).map_err(|err| ProviderError::Parse {
            message: format!("respuesta de refresco ilegible: {err}"),
        })?;

    Ok(StoredCredentials {
        access_token: parsed.access_token,
        // Si el proveedor no manda uno nuevo, el viejo sigue siendo válido.
        refresh_token: parsed
            .refresh_token
            .unwrap_or_else(|| refresh_token.to_owned()),
        expires_at: now_ms + parsed.expires_in * 1_000,
        subscription_type: None,
    })
}

// --------------------------------------------------------------------- consulta

pub fn snapshot(http: &dyn Http, access_token: &str) -> ProviderResult<ProviderSnapshot> {
    let usage = fetch(http, access_token, "/api/oauth/usage")?;
    let windows = parse_usage(&usage)?;

    // El perfil es accesorio: si falla, la tarjeta se muestra igual sin email ni
    // plan. Un dato de etiqueta no debe voltear una lectura de cuota válida.
    let (email, plan) = match fetch(http, access_token, "/api/oauth/profile") {
        Ok(profile) => parse_profile(&profile).unwrap_or((None, None)),
        Err(_) => (None, None),
    };

    Ok(ProviderSnapshot {
        windows,
        email,
        plan,
    })
}

fn fetch(http: &dyn Http, access_token: &str, path: &str) -> ProviderResult<String> {
    let response = http
        .send(
            Request::get(format!("{API}{path}"))
                .bearer(access_token)
                .header("anthropic-beta", BETA)
                .header("Content-Type", "application/json")
                .header("User-Agent", USER_AGENT),
        )
        .map_err(|message| ProviderError::Transport { message })?;

    match response.status {
        401 | 403 => Err(ProviderError::Auth {
            message: "sesión de Claude vencida".into(),
            remedy: Some("claude /login".into()),
        }),
        status if !(200..300).contains(&status) => Err(ProviderError::Transport {
            message: format!("HTTP {status} en {path}"),
        }),
        _ => Ok(response.body),
    }
}

// --------------------------------------------------------------------- parseo

#[derive(Debug, Deserialize)]
struct UsageResponse {
    five_hour: Option<Bucket>,
    seven_day: Option<Bucket>,
    seven_day_opus: Option<Bucket>,
    seven_day_sonnet: Option<Bucket>,
}

#[derive(Debug, Deserialize)]
struct Bucket {
    /// 0..100, no fracción.
    utilization: Option<f32>,
    resets_at: Option<String>,
}

/// Se leen las claves con nombre en vez de `limits[]` porque son las que el CLI
/// usa para su propio panel, y traen las ventanas por modelo que `limits[]` solo
/// expone cuando están activas.
pub fn parse_usage(json: &str) -> ProviderResult<Vec<UsageWindow>> {
    let parsed: UsageResponse = serde_json::from_str(json).map_err(|err| ProviderError::Parse {
        message: format!("respuesta de uso ilegible: {err}"),
    })?;

    let specs = [
        ("five_hour", "sesión", WindowKind::Session, FIVE_HOURS, parsed.five_hour),
        ("seven_day", "semana", WindowKind::Weekly, SEVEN_DAYS, parsed.seven_day),
        (
            "seven_day_opus",
            "semana · opus",
            WindowKind::Weekly,
            SEVEN_DAYS,
            parsed.seven_day_opus,
        ),
        (
            "seven_day_sonnet",
            "semana · sonnet",
            WindowKind::Weekly,
            SEVEN_DAYS,
            parsed.seven_day_sonnet,
        ),
    ];

    let windows = specs
        .into_iter()
        .filter_map(|(id, label, kind, seconds, bucket)| {
            let bucket = bucket?;
            Some(UsageWindow {
                id: id.to_owned(),
                label: label.to_owned(),
                kind,
                percent_used: bucket.utilization.unwrap_or(0.0),
                resets_at: bucket.resets_at.as_deref().and_then(parse_timestamp),
                window_seconds: Some(seconds),
            })
        })
        .collect::<Vec<_>>();

    if windows.is_empty() {
        return Err(ProviderError::Parse {
            message: "la respuesta no trajo ninguna ventana de uso".into(),
        });
    }
    Ok(windows)
}

#[derive(Debug, Deserialize)]
struct ProfileResponse {
    account: ProfileAccount,
}

#[derive(Debug, Deserialize)]
struct ProfileAccount {
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    has_claude_max: bool,
    #[serde(default)]
    has_claude_pro: bool,
}

pub fn parse_profile(json: &str) -> ProviderResult<(Option<String>, Option<String>)> {
    let parsed: ProfileResponse =
        serde_json::from_str(json).map_err(|err| ProviderError::Parse {
            message: format!("perfil ilegible: {err}"),
        })?;

    let plan = if parsed.account.has_claude_max {
        Some("max".to_owned())
    } else if parsed.account.has_claude_pro {
        Some("pro".to_owned())
    } else {
        None
    };
    Ok((parsed.account.email, plan))
}

/// El uuid identifica la cuenta de forma estable entre logueos, y es lo que
/// permite reconocer cuál de las cuentas guardadas es la que está viva en el CLI.
pub fn parse_account_uuid(json: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(json)
        .ok()?
        .get("account")?
        .get("uuid")?
        .as_str()
        .map(str::to_owned)
}

fn parse_timestamp(raw: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::DateTime::parse_from_rfc3339(raw)
        .ok()
        .map(|dt| dt.with_timezone(&chrono::Utc))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorte fiel de la respuesta real capturada de `/api/oauth/usage`.
    const USAGE: &str = r#"{
      "five_hour": {"utilization": 10.0, "resets_at": "2026-08-20T10:30:00.366948+00:00",
                    "limit_dollars": null, "used_dollars": null, "remaining_dollars": null},
      "seven_day": {"utilization": 51.0, "resets_at": "2026-08-24T01:00:00.366965+00:00",
                    "limit_dollars": null, "used_dollars": null, "remaining_dollars": null},
      "seven_day_opus": null,
      "seven_day_sonnet": null,
      "nimbus_quill": {"utilization": 0.0, "resets_at": null},
      "limits": [{"kind":"session","group":"session","percent":10,"severity":"normal",
                  "resets_at":"2026-08-20T10:30:00.366948+00:00","scope":null,"is_active":false}],
      "member_dashboard_available": false
    }"#;

    const PROFILE: &str = r#"{
      "account": {"uuid":"84eeeda3-57f2-42c6-9c6e-8df339b79bff","full_name":"Pablo",
                  "email":"alguien@ejemplo.cl","has_claude_max":false,"has_claude_pro":true},
      "organization": {"organization_type":"claude_pro"}
    }"#;

    #[test]
    fn lee_las_dos_ventanas_y_descarta_las_nulas() {
        let windows = parse_usage(USAGE).expect("debe parsear");
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].id, "five_hour");
        assert_eq!(windows[0].percent_used, 10.0);
        assert_eq!(windows[0].kind, WindowKind::Session);
        assert_eq!(windows[1].id, "seven_day");
        assert_eq!(windows[1].percent_used, 51.0);
        assert!(windows[0].resets_at.is_some());
    }

    /// `utilization` es porcentaje directo. Si alguna vez se lo tratara como
    /// fracción, la UI mostraría 0 % con la cuota casi llena.
    #[test]
    fn utilization_es_porcentaje_no_fraccion() {
        let windows = parse_usage(USAGE).unwrap();
        assert!(windows.iter().any(|w| w.percent_used > 1.0));
    }

    #[test]
    fn deriva_el_plan_del_perfil() {
        let (email, plan) = parse_profile(PROFILE).unwrap();
        assert_eq!(email.as_deref(), Some("alguien@ejemplo.cl"));
        assert_eq!(plan.as_deref(), Some("pro"));
        assert_eq!(
            parse_account_uuid(PROFILE).as_deref(),
            Some("84eeeda3-57f2-42c6-9c6e-8df339b79bff")
        );
    }

    #[test]
    fn una_respuesta_sin_ventanas_es_error_y_no_una_tarjeta_vacia() {
        assert!(parse_usage(r#"{"five_hour": null, "seven_day": null}"#).is_err());
    }

    #[test]
    fn el_token_se_considera_vencido_con_margen() {
        let creds = StoredCredentials {
            access_token: "a".into(),
            refresh_token: "r".into(),
            expires_at: 1_000_000,
            subscription_type: None,
        };
        assert!(creds.is_expired(950_000), "30 s antes ya cuenta como vencido");
        assert!(!creds.is_expired(800_000));
    }
}
