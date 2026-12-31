// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M467 front panel: the module's face as the XTM draws it (face.json, written by the XTM's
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
    let (w, h) = RACK.size(1.5);
    EguiState::from_size(w, h)
}

struct Wired<'a> {
    p: &'a M467Params,
    t: &'a Telemetry,
}

impl Wiring for Wired<'_> {
    fn bind(&self, key: &str) -> Option<Bind> {
        let p = self.p;
        Some(match key {
            "gate" => Bind::parameter(&p.gate),
            "thld_db" => Bind::parameter(&p.thld),
            "atten_db" => Bind::parameter(&p.atten),
            "rls_s" => Bind::parameter(&p.rls),
            "comp_tie" => Bind::radio(&[&p.tie_out, &p.tie1, &p.tie2]),
            _ => return None,
        })
    }

    fn meter(&self, name: &str) -> f32 {
        match name {
            "open" => f32::from(u8::from(self.t.open.load(Ordering::Relaxed))),
            "vu" => Telemetry::get(&self.t.vu),
            _ => 0.0,
        }
    }
}

pub fn create(params: Arc<M467Params>, tel: Arc<Telemetry>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |ctx, _| wbs_panel::setup(ctx), move |ctx, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            RACK.show(ui, setter, &Wired { p: &params, t: &tel });
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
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
        let p = M467Params::default();
        let t = Telemetry::default();
        let w = Wired { p: &p, t: &t };
        for k in RACK.faces[0].keys() {
            assert!(w.bind(k).is_some() || UNBOUND.contains(&k), "{k} has no parameter");
        }
    }
}
