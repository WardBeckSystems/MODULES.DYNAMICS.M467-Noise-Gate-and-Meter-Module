// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M467 front panel: the module's face as the XTM (Ward-Beck XTM console) draws it (face.json, written by the XTM's
//! tools/plugin-faces.mjs from Compressor.WBSps.ca/web/M467.ts), its keys and knobs on this plugin's parameters.
//!
//! The face's KEY level is the Audio Tap's (its keyed gate): drawn, at rest. The FAST lever is not on the XTM's face:
//! it stays a parameter (the host's automation, the generic editor).

use crate::plugin::{M467Params, Telemetry};
use nih_plug::prelude::*;
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock};
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{Bind, Rack, Wiring};

static RACK: LazyLock<Rack> = LazyLock::new(|| Rack::new(include_str!("../face.json")));

pub fn default_state() -> Arc<EguiState> {
    let (width, height) = RACK.size(1.5);
    EguiState::from_size(width, height)
}

struct Wired<'a> {
    parameters: &'a M467Params,
    telemetry: &'a Telemetry,
}

impl Wiring for Wired<'_> {
    fn bind(&self, key: &str) -> Option<Bind> {
        let parameters = self.parameters;
        Some(match key {
            "gate" => Bind::parameter(&parameters.gate),
            "thld_db" => Bind::parameter(&parameters.threshold),
            "atten_db" => Bind::parameter(&parameters.attenuation),
            "rls_s" => Bind::parameter(&parameters.release),
            "comp_tie" => Bind::radio(&[&parameters.tie_out, &parameters.tie1, &parameters.tie2]),
            _ => return None,
        })
    }

    fn meter(&self, name: &str) -> f32 {
        match name {
            "open" => f32::from(u8::from(self.telemetry.open.load(Ordering::Relaxed))),
            "vu" => Telemetry::get(&self.telemetry.vu),
            _ => 0.0,
        }
    }
}

pub fn create(params: Arc<M467Params>, telemetry: Arc<Telemetry>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |context, _| wbs_panel::setup(context), move |context, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE).show(context, |ui| {
            RACK.show(ui, setter, &Wired { parameters: &params, telemetry: &telemetry });
        });
        context.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// what the face has that this plugin does not
    const UNBOUND: [&str; 1] = ["key_db"];

    /// Every knob and key of the face turns one of this plugin's parameters.
    #[test]
    fn the_face_is_wired() {
        let parameters = M467Params::default();
        let telemetry = Telemetry::default();
        let wiring = Wired { parameters: &parameters, telemetry: &telemetry };
        for key in RACK.faces[0].keys() {
            assert!(wiring.bind(key).is_some() || UNBOUND.contains(&key), "{key} has no parameter");
        }
    }
}
