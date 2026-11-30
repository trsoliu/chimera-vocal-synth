//! Speaker-dependent adjustments to the physical voice.
use serde::{Deserialize, Serialize};

/// Ratios are relative to the selected body. The pulse offsets apply after the source controls
/// set the open phase and closing slope. None of these values describes a phoneme or an audio take.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PhysicalTimbre {
    pub pharynx_ratio: f64,
    pub tongue_radius_ratio: f64,
    pub lip_width_ratio: f64,
    pub pharynx_area_ratio: f64,
    pub oral_area_ratio: f64,
    pub front_area_ratio: f64,
    /// Area multipliers at the glottis, mid-pharynx, velum, mid-mouth, and lips.
    pub tract_section_area_ratios: [f64; 5],
    pub nasal_length_ratio: f64,
    pub nasal_area_ratio: f64,
    /// Acoustic opening at the same velum pose. A completely closed port remains closed.
    pub velum_port_area_ratio: f64,
    pub open_quotient_offset: f64,
    pub pulse_skew_offset: f64,
    pub closure_sharpness_offset: f64,
    pub opening_bend: f64,
    pub closing_bend: f64,
    pub glottal_leak_ratio: f64,
    pub roughness: Option<f64>,
    pub aspiration_ratio: f64,
    pub frication_ratio: f64,
    pub viscous_loss_ratio: f64,
}

impl Default for PhysicalTimbre {
    fn default() -> Self {
        Self {
            pharynx_ratio: 1.0,
            tongue_radius_ratio: 1.0,
            lip_width_ratio: 1.0,
            pharynx_area_ratio: 1.0,
            oral_area_ratio: 1.0,
            front_area_ratio: 1.0,
            tract_section_area_ratios: [1.0; 5],
            nasal_length_ratio: 1.0,
            nasal_area_ratio: 1.0,
            velum_port_area_ratio: 1.0,
            open_quotient_offset: 0.0,
            pulse_skew_offset: 0.0,
            closure_sharpness_offset: 0.0,
            opening_bend: 0.0,
            closing_bend: 0.0,
            glottal_leak_ratio: 1.0,
            roughness: None,
            aspiration_ratio: 1.0,
            frication_ratio: 1.0,
            viscous_loss_ratio: 1.0,
        }
    }
}

impl PhysicalTimbre {
    pub fn validate(self) -> Result<(), &'static str> {
        let ranges = [
            (self.pharynx_ratio, 0.78, 1.25),
            (self.tongue_radius_ratio, 0.85, 1.15),
            (self.lip_width_ratio, 0.80, 1.25),
            (self.pharynx_area_ratio, 0.50, 1.70),
            (self.oral_area_ratio, 0.50, 1.70),
            (self.front_area_ratio, 0.50, 1.70),
            (self.nasal_length_ratio, 0.80, 1.20),
            (self.nasal_area_ratio, 0.60, 1.55),
            (self.velum_port_area_ratio, 0.55, 1.45),
            (self.open_quotient_offset, -0.30, 0.30),
            (self.pulse_skew_offset, -0.25, 0.25),
            (self.closure_sharpness_offset, -0.50, 0.65),
            (self.opening_bend, -0.85, 0.85),
            (self.closing_bend, -0.85, 0.85),
            (self.glottal_leak_ratio, 0.30, 2.50),
            (self.roughness.unwrap_or(0.0), 0.0, 0.50),
            (self.aspiration_ratio, 0.35, 2.00),
            (self.frication_ratio, 0.35, 2.00),
            (self.viscous_loss_ratio, 0.50, 2.00),
        ];
        if ranges
            .into_iter()
            .all(|(value, lo, hi)| (lo..=hi).contains(&value))
            && self.tract_section_area_ratios.iter().all(|v| (0.60..=1.50).contains(v))
        {
            Ok(())
        } else {
            Err("invalid physical timbre parameter")
        }
    }
}
