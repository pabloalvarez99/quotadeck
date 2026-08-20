//! Datos de prueba para la Ola 0. Cubren a propósito **todos** los estados de
//! tarjeta —sano, atención, crítico, cargando, sesión vencida y sin soporte—
//! para poder validar el diseño completo antes de conectar la red.
//!
//! Los estados de Codex, Kimi y Grok replican lo que devuelve hoy la máquina:
//! credenciales presentes pero vencidas.

use chrono::{Duration, Utc};

use crate::model::{Account, AccountState, ProviderKind, Sample, UsageWindow, WindowKind};

pub fn accounts() -> Vec<Account> {
    let now = Utc::now();

    let window = |id: &str, label: &str, kind: WindowKind, percent: f32, left_secs: i64| {
        let span = match kind {
            WindowKind::Session => 18_000,
            WindowKind::Weekly => 604_800,
            _ => 0,
        };
        UsageWindow {
            id: id.to_owned(),
            label: label.to_owned(),
            kind,
            percent_used: percent,
            resets_at: Some(now + Duration::seconds(left_secs)),
            window_seconds: (span > 0).then_some(span),
        }
    };

    let history = |from: f32, to: f32| -> Vec<Sample> {
        (0..48)
            .map(|i| {
                let t = i as f32 / 47.0;
                // Rampa con una ondulación suave, para que el sparkline se vea
                // como uso real y no como una recta.
                let wobble = (t * 9.0).sin() * (to - from).abs() * 0.06;
                Sample {
                    at: now - Duration::minutes((47 - i) * 15),
                    percent: (from + (to - from) * t + wobble).clamp(0.0, 100.0),
                }
            })
            .collect()
    };

    vec![
        Account {
            id: "claude-a".into(),
            label: "Personal".into(),
            email: Some("pablo@ejemplo.cl".into()),
            plan: Some("pro".into()),
            provider: ProviderKind::Claude,
            state: AccountState::Ready {
                windows: vec![
                    window("five_hour", "sesión", WindowKind::Session, 37.0, 13_800),
                    window("seven_day", "semana", WindowKind::Weekly, 53.0, 325_000),
                ],
                refreshed_at: now,
            },
            history: history(12.0, 53.0),
        },
        Account {
            id: "claude-b".into(),
            label: "Trabajo".into(),
            email: Some("pablo@empresa.cl".into()),
            plan: Some("max".into()),
            provider: ProviderKind::Claude,
            state: AccountState::Ready {
                windows: vec![
                    window("five_hour", "sesión", WindowKind::Session, 82.0, 2_900),
                    window("seven_day", "semana", WindowKind::Weekly, 96.0, 190_000),
                ],
                refreshed_at: now,
            },
            history: history(41.0, 96.0),
        },
        Account {
            id: "claude-c".into(),
            label: "Reserva".into(),
            email: Some("pablo.alt@ejemplo.cl".into()),
            plan: Some("pro".into()),
            provider: ProviderKind::Claude,
            state: AccountState::Ready {
                windows: vec![
                    window("five_hour", "sesión", WindowKind::Session, 4.0, 16_200),
                    window("seven_day", "semana", WindowKind::Weekly, 12.0, 480_000),
                ],
                refreshed_at: now,
            },
            history: history(2.0, 12.0),
        },
        Account {
            id: "codex".into(),
            label: "ChatGPT".into(),
            email: None,
            plan: Some("plus".into()),
            provider: ProviderKind::Codex,
            state: AccountState::AuthRequired {
                message: "Sesión de Codex vencida.".into(),
                remedy: Some("codex".into()),
            },
            history: Vec::new(),
        },
        Account {
            id: "kimi".into(),
            label: "Kimi".into(),
            email: None,
            plan: None,
            provider: ProviderKind::Kimi,
            state: AccountState::Loading,
            history: Vec::new(),
        },
        Account {
            id: "grok".into(),
            label: "Grok".into(),
            email: None,
            plan: None,
            provider: ProviderKind::Grok,
            state: AccountState::AuthRequired {
                message: "Token de acceso de Grok vencido.".into(),
                remedy: Some("grok".into()),
            },
            history: Vec::new(),
        },
        Account {
            id: "gemini".into(),
            label: "Gemini".into(),
            email: None,
            plan: None,
            provider: ProviderKind::Gemini,
            state: AccountState::Unsupported {
                message: "Google no publica cuota de suscripción.".into(),
            },
            history: Vec::new(),
        },
    ]
}
