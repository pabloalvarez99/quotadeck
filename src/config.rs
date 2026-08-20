//! Configuración persistente en `%APPDATA%\quotadeck\config.toml`.
//!
//! Regla dura: **acá nunca va el valor de una credencial**. Solo el puntero —
//! qué proveedor, qué uuid de cuenta, y de dónde salió. El token vive en el
//! Windows Credential Manager (ver `vault.rs`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::ProviderKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_interval")]
    pub refresh_secs: u64,
    #[serde(default = "default_warn")]
    pub warn_at: f32,
    #[serde(default = "default_crit")]
    pub crit_at: f32,
    #[serde(default)]
    pub accounts: Vec<AccountConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountConfig {
    /// Identificador estable de la cuenta en el proveedor (uuid del perfil).
    pub id: String,
    pub label: String,
    pub provider: ProviderKindConfig,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub plan: Option<String>,
    /// Cuenta espejo: es la que está logueada en el CLI ahora mismo. QuotaDeck
    /// relee su archivo de credenciales en cada poll y **nunca la refresca**,
    /// porque refrescar rotaría el token y te desloguearía del CLI.
    #[serde(default)]
    pub mirror: bool,
    #[serde(default)]
    pub order: u32,
}

/// Espejo serializable de `ProviderKind`. Se mantiene aparte para que agregar
/// una variante interna no rompa un config ya escrito en disco.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKindConfig {
    Claude,
    Codex,
    Kimi,
    Grok,
    Gemini,
    Copilot,
    Cursor,
}

impl From<ProviderKindConfig> for ProviderKind {
    fn from(value: ProviderKindConfig) -> Self {
        match value {
            ProviderKindConfig::Claude => Self::Claude,
            ProviderKindConfig::Codex => Self::Codex,
            ProviderKindConfig::Kimi => Self::Kimi,
            ProviderKindConfig::Grok => Self::Grok,
            ProviderKindConfig::Gemini => Self::Gemini,
            ProviderKindConfig::Copilot => Self::Copilot,
            ProviderKindConfig::Cursor => Self::Cursor,
        }
    }
}

fn default_interval() -> u64 {
    300
}

fn default_warn() -> f32 {
    crate::model::WARN_AT
}

fn default_crit() -> f32 {
    crate::model::CRIT_AT
}

impl Default for Config {
    fn default() -> Self {
        Self {
            refresh_secs: default_interval(),
            warn_at: default_warn(),
            crit_at: default_crit(),
            accounts: Vec::new(),
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("quotadeck").join("config.toml")
    }

    /// Un config ilegible no debe voltear la app: se reporta y se arranca vacío,
    /// que es recuperable desde la UI, en vez de morir al inicio.
    pub fn load() -> (Self, Option<String>) {
        let path = Self::path();
        match std::fs::read_to_string(&path) {
            Ok(text) => match toml::from_str::<Self>(&text) {
                Ok(config) => (config, None),
                Err(err) => (
                    Self::default(),
                    Some(format!("config inválido en {}: {err}", path.display())),
                ),
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (Self::default(), None),
            Err(err) => (
                Self::default(),
                Some(format!("no se pudo leer {}: {err}", path.display())),
            ),
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, toml::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn sorted_accounts(&self) -> Vec<&AccountConfig> {
        let mut accounts: Vec<&AccountConfig> = self.accounts.iter().collect();
        accounts.sort_by_key(|a| (a.order, a.label.clone()));
        accounts
    }
}
