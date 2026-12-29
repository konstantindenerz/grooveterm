use super::Panel;
use crate::controls::*;
use panelkit::Plot;
use ratatui_core::layout::Rect;
use std::f32::consts::TAU;

/// Samples across the display
const WINDOW: f32 = 784.0;

impl Panel<'_> {
    /// Output while running. Stopped, the filter curve or the shape of the bass drum.
    pub fn display(&mut self, area: Rect) {
        let theme = self.theme;
        let knob = |i: usize| self.app.song.knobs[i] as f32 / 99.0;
        if self.app.playback.running {
            let wave = &self.app.playback.wave;
            // Starting at a rising edge keeps the picture still
            let start = (1..900.min(wave.len())).find(|i| wave[i - 1] <= 0.0 && wave[*i] > 0.0).unwrap_or(0);
            let output = |x: f32| wave.get(start + (x * WINDOW) as usize).copied().unwrap_or(0.0) * 1.47;
            self.put(Plot::new(&theme, "OUTPUT", &output).line(theme.led), area);
        } else if self.app.machine == Machine::Drums {
            let (hz, decay) = crate::engine::kick_shape(&self.app.song.knobs);
            let (hz, decay) = (hz as f32, decay as f32);
            let kick = |x: f32| 0.9 * (TAU * x * 0.24 * hz).sin() * (-x * 0.24 / decay).exp();
            self.put(Plot::new(&theme, "BASS DRUM", &kick), area);
        } else {
            let center = (4.0 + knob(CUTOFF) * 40.0) / 56.0;
            let damp = 1.25 - knob(RESO) * 1.08;
            let response = |x: f32| {
                let f = ((x - center) * 56.0 / 6.0).exp2();
                let octaves = -(1.0 - f * f).hypot(f * damp).log2();
                octaves * 0.34 - 0.16
            };
            self.put(Plot::new(&theme, "FILTER", &response).filled(), area);
        }
    }
}
