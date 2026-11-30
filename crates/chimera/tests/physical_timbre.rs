use chimera::{
    anatomy::human::{ArticKey, ArticPatch, BODY_MALE, HumanArtic, NEUTRAL},
    voice::{
        human_voice::{HumanVoice, SourcePatch},
        timbre::PhysicalTimbre,
    },
};

fn sustain(mut voice: HumanVoice, block_size: usize) -> Vec<f32> {
    voice.set_source(&SourcePatch::f0(165.0));
    voice.set_gate(1.0);
    let mut audio = vec![0.0; (voice.fs_out * 0.2) as usize];
    for block in audio.chunks_mut(block_size) {
        voice.render(block);
    }
    audio
}

#[test]
fn default_timbre_preserves_the_voice() {
    let ordinary = HumanVoice::new(48000.0, BODY_MALE, 2);
    let calibrated =
        HumanVoice::with_timbre(48000.0, BODY_MALE, 2, PhysicalTimbre::default()).unwrap();
    assert_eq!(sustain(ordinary, 128), sustain(calibrated, 128));
}

#[test]
fn timbre_is_applied_in_the_airway_and_survives_source_changes() {
    let timbre = PhysicalTimbre {
        opening_bend: 0.65,
        closing_bend: -0.65,
        pharynx_area_ratio: 1.3,
        oral_area_ratio: 0.8,
        ..Default::default()
    };
    for rate in [16000.0, 48000.0, 96000.0] {
        let oversample = if rate > 60000.0 {
            1
        } else if rate < 32000.0 {
            4
        } else {
            2
        };
        let make_voice = || HumanVoice::with_timbre(rate, BODY_MALE, oversample, timbre).unwrap();
        let mut voice = make_voice();
        voice.set_source(&SourcePatch::f0(175.0));
        assert_eq!(voice.glottis.params.opening_bend, 0.65);
        assert_eq!(voice.airway.tract.area_law.pharynx.0, 2.6);
        let audio = sustain(make_voice(), 29);
        assert!(audio.iter().all(|x| x.is_finite()));
        assert!(audio.iter().any(|x| x.abs() > 0.05));
        assert_eq!(audio, sustain(make_voice(), 128));
        assert_ne!(
            audio,
            sustain(HumanVoice::new(rate, BODY_MALE, oversample), 128)
        );
    }
}

#[test]
fn calibrated_nasal_geometry_changes_the_open_branch() {
    let timbre: PhysicalTimbre = serde_json::from_str(
        r#"{"nasal_length_ratio":0.85,"nasal_area_ratio":1.25,"velum_port_area_ratio":0.7}"#,
    )
    .unwrap();
    let make_tuned = || HumanVoice::with_timbre(48000.0, BODY_MALE, 2, timbre).unwrap();
    let make_normal = || HumanVoice::new(48000.0, BODY_MALE, 2);
    let mut tuned = make_tuned();
    let mut normal = make_normal();
    assert!(tuned.airway.nasal.n < normal.airway.nasal.n);
    let nasal_area = |voice: &HumanVoice| voice.airway.net.area[voice.airway.nasal.first_node()];
    assert!((nasal_area(&tuned) / nasal_area(&normal) - 1.25).abs() < 1e-12);
    let posture = HumanArtic { velum: 0.42, ..NEUTRAL };
    let normal_port = normal.airway.apply(&posture, 0.0).velum_port;
    let tuned_port = tuned.airway.apply(&posture, 0.0).velum_port;
    assert!((tuned_port - 0.7 * normal_port).abs() < 1e-12);
    assert_eq!(tuned.airway.apply(&NEUTRAL, 0.0).velum_port, 0.0);

    let nasal_audio = |mut voice: HumanVoice, block_size| {
        voice.set_articulation(&ArticPatch::default().with(ArticKey::Velum, 0.42), None);
        sustain(voice, block_size)
    };
    let actual = nasal_audio(make_tuned(), 128);
    assert!(actual.iter().all(|s| s.is_finite()));
    assert_eq!(actual, nasal_audio(make_tuned(), 67));
    assert_ne!(actual, nasal_audio(make_normal(), 128));
}

#[test]
fn rejects_nonphysical_inputs_before_rendering() {
    let bad = PhysicalTimbre {
        opening_bend: -1.5,
        ..Default::default()
    };
    assert!(HumanVoice::with_timbre(48000.0, BODY_MALE, 2, bad).is_err());
}
