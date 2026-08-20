//! Tipos de dominio. Deliberadamente agnósticos al proveedor: la UI nunca asume
//! que una cuenta tiene ventana de 5 h, ni cuántas cuentas hay.

use chrono::{DateTime, Duration, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProviderKind {
    Claude,
    Codex,
    Kimi,
    Grok,
    Gemini,
    Copilot,
    Cursor,
}

impl ProviderKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "Codex",
            Self::Kimi => "Kimi",
            Self::Grok => "Grok",
            Self::Gemini => "Gemini",
            Self::Copilot => "Copilot",
            Self::Cursor => "Cursor",
        }
    }

    /// Color de marca. Se usa solo en el encabezado de la tarjeta: los medidores
    /// se pintan por estado, no por marca, porque el color ahí comunica urgencia.
    pub fn accent(self) -> (u8, u8, u8) {
        match self {
            Self::Claude => (0xD9, 0x77, 0x57),
            Self::Codex => (0x10, 0xA3, 0x7F),
            Self::Kimi => (0x7C, 0x5C, 0xFF),
            Self::Grok => (0xC9, 0xCD, 0xD3),
            Self::Gemini => (0x42, 0x85, 0xF4),
            Self::Copilot => (0x89, 0x57, 0xE5),
            Self::Cursor => (0x3B, 0x82, 0xF6),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    /// Ventana corta rodante (5 h en Claude, `primary_window` en Codex).
    Session,
    /// Ventana larga (7 d).
    Weekly,
    /// Saldo o créditos, sin ventana temporal.
    Credits,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Ok,
    Warn,
    Crit,
}

/// Umbrales alineados con los de las alertas para que el color de la UI y el
/// momento en que suena la notificación nunca se contradigan.
pub const WARN_AT: f32 = 80.0;
pub const CRIT_AT: f32 = 95.0;

impl Severity {
    pub fn from_percent(percent: f32) -> Self {
        if percent >= CRIT_AT {
            Self::Crit
        } else if percent >= WARN_AT {
            Self::Warn
        } else {
            Self::Ok
        }
    }
}

#[derive(Debug, Clone)]
pub struct UsageWindow {
    pub id: String,
    pub label: String,
    pub kind: WindowKind,
    pub percent_used: f32,
    pub resets_at: Option<DateTime<Utc>>,
    pub window_seconds: Option<i64>,
}

impl UsageWindow {
    pub fn severity(&self) -> Severity {
        Severity::from_percent(self.percent_used)
    }

    /// Cuánto falta para el reset. `None` si la ventana no tiene reloj.
    pub fn time_left(&self, now: DateTime<Utc>) -> Option<Duration> {
        self.resets_at.map(|r| (r - now).max(Duration::zero()))
    }

    /// Fracción 0..1 de la ventana ya transcurrida. Es la base del marcador de
    /// ritmo: si el uso va por encima de esto, estás quemando más rápido que el
    /// reloj y la ventana se te acaba antes de que resetee.
    pub fn elapsed_fraction(&self, now: DateTime<Utc>) -> Option<f32> {
        let (resets_at, window_seconds) = (self.resets_at?, self.window_seconds?);
        if window_seconds <= 0 {
            return None;
        }
        let left = (resets_at - now).num_seconds().clamp(0, window_seconds);
        Some(1.0 - left as f32 / window_seconds as f32)
    }

    /// Puntos porcentuales de reserva: positivo = vas más lento que el reloj.
    pub fn pace_reserve(&self, now: DateTime<Utc>) -> Option<f32> {
        self.elapsed_fraction(now)
            .map(|elapsed| elapsed * 100.0 - self.percent_used)
    }
}

/// Una muestra histórica, para el sparkline y el cálculo de ritmo.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub at: DateTime<Utc>,
    pub percent: f32,
}

#[derive(Debug, Clone)]
pub enum AccountState {
    Loading,
    Ready {
        windows: Vec<UsageWindow>,
        refreshed_at: DateTime<Utc>,
    },
    /// El proveedor respondió, pero la sesión local está vencida. `remedy` es el
    /// comando exacto que la destraba, para no dejar al usuario adivinando.
    AuthRequired {
        message: String,
        remedy: Option<String>,
    },
    Error {
        message: String,
    },
    /// El proveedor no publica cuota (hoy: Gemini). No se inventa un número.
    Unsupported {
        message: String,
    },
}

#[derive(Debug, Clone)]
pub struct Account {
    pub id: String,
    pub label: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub provider: ProviderKind,
    pub state: AccountState,
    /// Historial de la ventana que manda, para el sparkline de la tarjeta.
    pub history: Vec<Sample>,
}

impl Account {
    pub fn windows(&self) -> &[UsageWindow] {
        match &self.state {
            AccountState::Ready { windows, .. } => windows,
            _ => &[],
        }
    }

    /// La ventana que realmente te limita: la de mayor uso. Es la que decide el
    /// color de la tarjeta y la que se compara entre cuentas para recomendar.
    pub fn binding_window(&self) -> Option<&UsageWindow> {
        self.windows()
            .iter()
            .max_by(|a, b| a.percent_used.total_cmp(&b.percent_used))
    }

    pub fn severity(&self) -> Severity {
        self.binding_window()
            .map(UsageWindow::severity)
            .unwrap_or(Severity::Ok)
    }

    /// Porcentaje libre efectivo, acotado por la ventana más exigida.
    pub fn headroom(&self) -> Option<f32> {
        self.binding_window()
            .map(|w| (100.0 - w.percent_used).clamp(0.0, 100.0))
    }
}

/// Cuál conviene usar ahora: la de mayor holgura entre las que están listas.
pub fn recommended(accounts: &[Account]) -> Option<&Account> {
    accounts
        .iter()
        .filter(|a| matches!(a.state, AccountState::Ready { .. }))
        .max_by(|a, b| {
            a.headroom()
                .unwrap_or(0.0)
                .total_cmp(&b.headroom().unwrap_or(0.0))
        })
}

/// "3 h 12 m", "4 d 6 h", "12 m". Formato corto, sin ceros a la izquierda.
pub fn humanize(d: Duration) -> String {
    let total = d.num_seconds().max(0);
    let (days, hours, mins) = (total / 86_400, (total % 86_400) / 3_600, (total % 3_600) / 60);
    if days > 0 {
        format!("{days} d {hours} h")
    } else if hours > 0 {
        format!("{hours} h {mins:02} m")
    } else {
        format!("{mins} m")
    }
}
