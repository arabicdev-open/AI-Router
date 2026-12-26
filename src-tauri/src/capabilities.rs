#![allow(dead_code)]
use crate::models::{ModelCapabilities, ModelEntry, ModelFilterQuery, ModelTraits};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct RegistryFile {
    models: Vec<RegistryEntry>,
}

#[derive(Debug, Deserialize)]
struct RegistryEntry {
    pattern: String,
    capabilities: ModelCapabilities,
    traits: ModelTraits,
    context_window: i64,
}

pub struct CapabilityResolver {
    entries: Vec<RegistryEntry>,
}

impl CapabilityResolver {
    pub fn from_embedded_json() -> Self {
        let raw = include_str!("../capabilities_registry.json");
        let parsed: RegistryFile = serde_json::from_str(raw).unwrap_or(RegistryFile { models: vec![] });
        Self {
            entries: parsed.models,
        }
    }

    /// 3-tier resolution: (1) Live provider metadata -> (2) Local registry -> (3) Heuristic inference
    pub fn resolve(
        &self,
        remote_model_id: &str,
        live_context: Option<i64>,
        live_modality_hint: Option<&str>,
    ) -> (ModelCapabilities, ModelTraits, i64, &'static str, bool) {
        let lower = remote_model_id.to_lowercase();

        // Tier 2: Registry exact/substring match
        for entry in &self.entries {
            if lower.contains(&entry.pattern.to_lowercase()) {
                let ctx = live_context.unwrap_or(entry.context_window);
                return (
                    entry.capabilities.clone(),
                    entry.traits.clone(),
                    ctx,
                    "registry",
                    true,
                );
            }
        }

        // Tier 3: Safe heuristic inference (marked unverified so user can toggle)
        let mut caps = ModelCapabilities {
            text: true,
            ..Default::default()
        };
        let mut traits = ModelTraits::default();

        if lower.contains("vision") || lower.contains("-vl") || lower.contains("omni") {
            caps.vision = true;
        }
        if lower.contains("flux") || lower.contains("sdxl") || lower.contains("image") {
            caps.text = false;
            caps.image_gen = true;
        }
        if lower.contains("whisper") || lower.contains("transcribe") {
            caps.text = false;
            caps.audio_in = true;
        }
        if lower.contains("tts") || lower.contains("orpheus") || lower.contains("sonic") {
            caps.text = false;
            caps.audio_out = true;
        }
        if lower.contains("video") {
            caps.video = true;
        }
        if lower.contains("coder") || lower.contains("codestral") || lower.contains("devstral") {
            traits.coding = true;
            caps.tools = true;
        }
        if lower.contains("flash") || lower.contains("lite") || lower.contains("instant") || lower.contains("nano") {
            traits.fast = true;
        }
        if lower.contains("live") || lower.contains("realtime") {
            traits.realtime = true;
        }
        if lower.contains("reason") || lower.contains("r1") || lower.contains("thinking") {
            caps.reasoning = true;
        }
        if let Some(mod_hint) = live_modality_hint {
            let m = mod_hint.to_lowercase();
            if m.contains("image->") || m.contains("+image") {
                caps.vision = true;
            }
            if m.contains("->image") {
                caps.image_gen = true;
            }
            if m.contains("audio") {
                caps.audio_in = true;
            }
        }

        (caps, traits, live_context.unwrap_or(32768), "inferred", false)
    }

    pub fn has_tag(model: &ModelEntry, tag: &str) -> bool {
        match tag {
            "text" => model.capabilities.text,
            "vision" => model.capabilities.vision,
            "image_gen" => model.capabilities.image_gen,
            "video" => model.capabilities.video,
            "audio_in" => model.capabilities.audio_in,
            "audio_out" => model.capabilities.audio_out,
            "audio" => model.capabilities.audio_in || model.capabilities.audio_out,
            "tools" => model.capabilities.tools,
            "reasoning" => model.capabilities.reasoning,
            "json" => model.capabilities.json,
            "coding" => model.traits.coding,
            "fast" => model.traits.fast,
            "realtime" => model.traits.realtime,
            _ => false,
        }
    }

    pub fn filter_models<'a>(models: &'a [ModelEntry], q: &ModelFilterQuery) -> Vec<&'a ModelEntry> {
        models
            .iter()
            .filter(|m| {
                if q.only_selected && !m.is_selected {
                    return false;
                }
                if q.no_training_only && m.trains_on_free_data {
                    return false;
                }
                if q.min_context_window > 0 && m.context_window < q.min_context_window {
                    return false;
                }
                if let Some(ref s) = q.search_text {
                    let s_low = s.to_lowercase();
                    if !m.remote_model_id.to_lowercase().contains(&s_low)
                        && !m.display_name.to_lowercase().contains(&s_low)
                    {
                        return false;
                    }
                }
                if !q.tags.is_empty() {
                    if q.match_all {
                        if !q.tags.iter().all(|t| Self::has_tag(m, t)) {
                            return false;
                        }
                    } else if !q.tags.iter().any(|t| Self::has_tag(m, t)) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }
}
