//! Adaptadores de proveedor.
//!
//! El transporte se abstrae detrás de `Http` a propósito: deja los adaptadores
//! testeables contra los JSON reales capturados de cada proveedor, sin red y sin
//! credenciales en los tests. La implementación concreta vive en `crate::http`.

pub mod claude;

use crate::model::UsageWindow;

#[derive(Debug, Clone)]
pub struct ProviderSnapshot {
    pub windows: Vec<UsageWindow>,
    pub email: Option<String>,
    pub plan: Option<String>,
}

#[derive(Debug)]
pub enum ProviderError {
    /// La credencial local está vencida o no existe. `remedy` es el comando
    /// exacto que la destraba, para que la tarjeta no diga solo "falló".
    Auth {
        message: String,
        remedy: Option<String>,
    },
    /// El proveedor no publica cuota de suscripción (hoy: Gemini).
    Unsupported {
        message: String,
    },
    Transport {
        message: String,
    },
    Parse {
        message: String,
    },
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auth { message, .. }
            | Self::Unsupported { message }
            | Self::Transport { message }
            | Self::Parse { message } => f.write_str(message),
        }
    }
}

impl std::error::Error for ProviderError {}

pub type ProviderResult<T> = Result<T, ProviderError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

pub struct Request {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

impl Request {
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: Method::Get,
            url: url.into(),
            headers: Vec::new(),
            body: None,
        }
    }

    pub fn post_json(url: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            method: Method::Post,
            url: url.into(),
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: Some(body.into()),
        }
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn bearer(self, token: &str) -> Self {
        self.header("Authorization", format!("Bearer {token}"))
    }
}

pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

impl HttpResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Transporte mínimo. Deliberadamente sincrónico: el poller corre en su propio
/// hilo y hace una request cada varios minutos, así que un runtime async no
/// aportaría nada y sí costaría árbol de dependencias.
pub trait Http: Send + Sync {
    fn send(&self, request: Request) -> Result<HttpResponse, String>;
}
