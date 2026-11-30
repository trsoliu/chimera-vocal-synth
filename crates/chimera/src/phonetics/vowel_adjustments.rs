//! Speaker-specific changes to individual vowel targets before articulator motion is solved.
use std::collections::BTreeMap;

use crate::{
    anatomy::human::{ArticKey, ArticPatch, BodyMix},
    control::articulators::artic_spec,
    phonetics::{Plan, planner::vowel_artic},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct VowelAdjustment {
    pub jaw_cm: f64,
    pub tongue_x_cm: f64,
    pub tongue_y_cm: f64,
    pub lip_aperture_cm: f64,
    pub lip_protrusion_cm: f64,
    pub root_cm: f64,
    pub larynx_cm: f64,
}

impl VowelAdjustment {
    fn controls(self) -> [(ArticKey, f64, f64); 7] {
        [
            (ArticKey::Jaw, self.jaw_cm, 0.40),
            (ArticKey::TbX, self.tongue_x_cm, 0.40),
            (ArticKey::TbY, self.tongue_y_cm, 0.40),
            (ArticKey::LipAp, self.lip_aperture_cm, 0.30),
            (ArticKey::LipProt, self.lip_protrusion_cm, 0.40),
            (ArticKey::Root, self.root_cm, 0.40),
            (ArticKey::Larynx, self.larynx_cm, 0.45),
        ]
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct VowelAdjustments(BTreeMap<String, VowelAdjustment>);

impl VowelAdjustments {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn validate(&self, body: BodyMix) -> Result<(), String> {
        for (name, change) in &self.0 {
            if vowel_artic(name, body).is_none() {
                return Err(format!("unknown vowel target {name:?}"));
            }
            if !change
                .controls()
                .into_iter()
                .all(|(_, value, limit)| (-limit..=limit).contains(&value))
            {
                return Err(format!(
                    "vowel adjustment for {name:?} is outside its range"
                ));
            }
        }
        Ok(())
    }

    pub fn apply_to_articulation(&self, ipa: &str, patch: &mut ArticPatch) {
        if let Some(change) = self.0.get(ipa) {
            for (key, delta, _) in change.controls() {
                if delta != 0.0
                    && let Some(value) = patch.get(key)
                {
                    patch.set(key, offset(key, value, delta));
                }
            }
        }
    }

    /// Edits target positions in existing gestures, letting the planner's ordinary transitions
    /// blend the fitted vowels into their neighbors.
    pub fn apply_to_plan(&self, plan: &mut Plan) {
        for gesture in &mut plan.gestures {
            let Some(change) = gesture.label.and_then(|label| self.0.get(label.as_str())) else {
                continue;
            };
            for (key, delta, _) in change.controls() {
                if delta != 0.0
                    && let Some(value) = gesture.targets.get(key)
                {
                    gesture.targets.set(key, offset(key, value, delta));
                }
            }
        }
    }
}

fn offset(key: ArticKey, value: f64, delta: f64) -> f64 {
    let limits = artic_spec(key);
    (value + delta).clamp(limits.min, limits.max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        control::score::ControlKey,
        phonetics::{
            Segment,
            planner::{PlanOptions, plan_utterance},
        },
    };

    #[test]
    fn a_vowel_adjustment_changes_its_articulation_in_a_sentence_and_in_isolation() {
        let body = BodyMix::default();
        let options = PlanOptions {
            body,
            ..Default::default()
        };
        let phones = ["i", "n", "u"].map(Segment::new);
        let original = plan_utterance(&phones, &options);
        let tuning: VowelAdjustments = serde_json::from_str(r#"{"i":{"jaw_cm":0.15}}"#).unwrap();
        tuning.validate(body).unwrap();
        let mut tuned = original.clone();
        tuning.apply_to_plan(&mut tuned);
        let mut isolated = vowel_artic("i", body).unwrap();
        tuning.apply_to_articulation("i", &mut isolated);
        let mut changed = false;
        for (a, b) in original.gestures.iter().zip(&tuned.gestures) {
            if a.label_str() == "i" && a.targets.has(ArticKey::Jaw) {
                changed = true;
                assert_ne!(a.targets.get(ArticKey::Jaw), b.targets.get(ArticKey::Jaw));
                assert_eq!(b.targets.get(ArticKey::Jaw), isolated.get(ArticKey::Jaw));
                assert_eq!(a.targets.get(ControlKey::F0), b.targets.get(ControlKey::F0));
                assert_eq!(
                    (a.t0, a.t1, a.ramp_in, a.ramp_out),
                    (b.t0, b.t1, b.ramp_in, b.ramp_out)
                );
            } else {
                // Empty channels are represented by NaN and cannot be compared as f64 values.
                assert_eq!(
                    a.targets.iter().collect::<Vec<_>>(),
                    b.targets.iter().collect::<Vec<_>>()
                );
            }
        }
        assert!(changed);
        assert_eq!(original.segments, tuned.segments);
    }

    #[test]
    fn validates_labels_and_articulator_ranges() {
        let body = BodyMix::default();
        for json in [r#"{"q":{"jaw_cm":0.1}}"#, r#"{"i":{"jaw_cm":1.0}}"#] {
            let profile: VowelAdjustments = serde_json::from_str(json).unwrap();
            assert!(profile.validate(body).is_err());
        }
    }
}
