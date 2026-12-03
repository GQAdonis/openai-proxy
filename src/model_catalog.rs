use crate::codex::BackendProfile;

/// Built-in model metadata and fallback inventory used by model resolution,
/// model discovery, and CLI setup.
#[derive(Debug, Clone, Copy)]
pub struct ModelCatalogEntry {
    pub model_id: &'static str,
    pub context_length: u32,
    pub max_output_tokens: u32,
    pub supports_codex_backend: bool,
    pub supports_responses_api: bool,
    pub supports_chat_completions: bool,
    /// Some models report a smaller context window through the ChatGPT-subscription
    /// Codex backend than through the API-key backends. `None` when the context
    /// window is the same across all supported backends.
    pub codex_backend_context_override: Option<u32>,
}

impl ModelCatalogEntry {
    /// Context window for this model as served by `profile`. Applies
    /// `codex_backend_context_override` when `profile` is `ChatGptCodex`.
    pub fn context_length_for(&self, profile: BackendProfile) -> u32 {
        if profile == BackendProfile::ChatGptCodex {
            self.codex_backend_context_override
                .unwrap_or(self.context_length)
        } else {
            self.context_length
        }
    }

    /// Whether this model is available through `profile`.
    pub fn supports(&self, profile: BackendProfile) -> bool {
        match profile {
            BackendProfile::ChatGptCodex => self.supports_codex_backend,
            BackendProfile::OpenAiResponses => self.supports_responses_api,
            BackendProfile::OpenAiChatCompletions => self.supports_chat_completions,
        }
    }
}

pub const CATALOG: &[ModelCatalogEntry] = &[
    // GPT-6 family: the models currently available to ChatGPT-plan (Max/Pro)
    // Codex accounts. The native app-server `model/list` response is the
    // authoritative per-account inventory; these entries supply metadata for
    // it and act as the fallback inventory when native discovery is offline.
    // Limits mirror the gpt-6.1-sol tier and are not yet confirmed against
    // the upstream model cards.
    ModelCatalogEntry {
        model_id: "gpt-6.2-astra",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: true,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-6.2-sol",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: true,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    // gpt-6.1-sol: the default model. Before this entry existed, a
    // "gpt-6.1-sol" request matched neither the catalogue nor the `gpt-5.`
    // passthrough in `resolve_model` and was silently served as the gpt-5.5
    // fallback. Limits mirror the gpt-5.6-sol tier and are not yet confirmed
    // against the upstream model card.
    ModelCatalogEntry {
        model_id: "gpt-6.1-sol",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: true,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-6.1-terra",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: true,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-6-astra",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: true,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-6-sol",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: true,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-6-luna",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: true,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    // gpt-5.x entries are retained for the API-key backends, which OpenAI's
    // retirement notices explicitly exclude. The ChatGPT-subscription Codex
    // backend has retired them: gpt-5.5 on 2026-10-14, gpt-5.6-sol/terra
    // removed from the picker on 2026-12-02, and gpt-5.4-mini observed
    // rejected live with "model_not_in_accessible_catalog" on 2026-12-03.
    // `proxy.rs` still serves any of these when native discovery lists them
    // for the account (`native_match`), so the flags below only remove them
    // from the advertised ChatGPT inventory.
    ModelCatalogEntry {
        model_id: "gpt-5.5",
        context_length: 1_000_000,
        max_output_tokens: 32_768,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: Some(400_000),
    },
    ModelCatalogEntry {
        model_id: "gpt-5.5-pro",
        context_length: 1_000_000,
        max_output_tokens: 32_768,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-5.4",
        context_length: 400_000,
        max_output_tokens: 32_768,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-5.4-mini",
        context_length: 200_000,
        max_output_tokens: 16_384,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-5.4-nano",
        context_length: 128_000,
        max_output_tokens: 8_192,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    // gpt-5.3-codex, gpt-5.3-chat, gpt-5.2-chat: confirmed rejected by the live
    // ChatGPT-subscription Codex backend (2026-07-17, 400 "not supported when
    // using Codex with a ChatGPT account") -- supports_codex_backend is false
    // for all three even though the API-key backends were not observed to
    // reject them.
    ModelCatalogEntry {
        model_id: "gpt-5.3-codex",
        context_length: 400_000,
        max_output_tokens: 32_768,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-5.3-chat",
        context_length: 128_000,
        max_output_tokens: 16_384,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-5.2-chat",
        context_length: 128_000,
        max_output_tokens: 16_384,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    // gpt-5.6 (released 2026-07-09) shipped as three named tiers instead of
    // the older per-generation suffix scheme. The ChatGPT-subscription Codex
    // backend retired Sol and Terra from the picker on 2026-12-02 (with an
    // automatic switch to gpt-6.2-sol / gpt-6.1-terra on 2026-12-23), so all
    // three are now marked unavailable on that backend; native discovery can
    // still re-admit them per account. The bare "gpt-5.6" string was rejected
    // upstream even while supported, hence the alias in `ALIASES` below
    // rather than a fourth catalogue entry.
    ModelCatalogEntry {
        model_id: "gpt-5.6-sol",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-5.6-terra",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
    ModelCatalogEntry {
        model_id: "gpt-5.6-luna",
        context_length: 1_050_000,
        max_output_tokens: 128_000,
        supports_codex_backend: false,
        supports_responses_api: true,
        supports_chat_completions: true,
        codex_backend_context_override: None,
    },
];

/// Legacy aliases that resolve to a canonical `CATALOG` entry by `model_id`.
pub const ALIASES: &[(&str, &str)] = &[
    ("gpt-5.6", "gpt-5.6-sol"),
    ("codex-mini", "gpt-5.4-mini"),
    ("gpt-4o-mini", "gpt-5.4-mini"),
    // Legacy OpenAI model names previously mapped to gpt-5.3-codex, which the
    // ChatGPT-subscription Codex backend now rejects (confirmed 2026-07-17).
    // Remapped to gpt-5.4, which is confirmed live-working on every backend.
    ("gpt-4o", "gpt-5.4"),
    ("gpt-4o-2024-11-20", "gpt-5.4"),
    ("gpt-4", "gpt-5.4"),
    ("gpt-4-turbo", "gpt-5.4"),
    ("gpt-4-turbo-preview", "gpt-5.4"),
    ("gpt-3.5-turbo", "gpt-5.4"),
    ("gpt-3.5-turbo-0125", "gpt-5.4"),
];

/// Resolve a requested model id to its canonical catalogue entry, following
/// `ALIASES` first. Returns `None` for anything not in the catalogue —
/// callers handle the `gpt-5.*` passthrough and default fallback themselves.
pub fn lookup(model_id: &str) -> Option<&'static ModelCatalogEntry> {
    let canonical = ALIASES
        .iter()
        .find(|(alias, _)| *alias == model_id)
        .map(|(_, canon)| *canon)
        .unwrap_or(model_id);
    CATALOG.iter().find(|entry| entry.model_id == canonical)
}
