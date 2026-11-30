use chimera::phonetics::{
    mandarin::MandarinG2P,
    planner::{PlanOptions, plan_utterance},
};

fn check_boundary(text: &str, nasal: &str, is_coda: bool) {
    let phrases = MandarinG2P::new().to_phrases(text);
    let plan = plan_utterance(&phrases[0].segments, &PlanOptions::default());
    let nasal = plan.segments.iter().find(|s| s.ipa == nasal).unwrap();
    let first_rhyme_end = plan.gestures.iter().filter(|g| g.label_str() == "pitch").nth(1).unwrap().t1;
    let expected = if is_coda { nasal.t1 } else { nasal.t0 };
    assert_eq!(first_rhyme_end, expected, "first tone ends at the wrong boundary for {text}");
}

#[test]
fn tone_holds_through_a_nasal_coda_before_an_onsetless_syllable() {
    check_boundary("xin1 an1", "n", true);
    check_boundary("qing1 an1", "ŋ", true);
}

#[test]
fn tone_leaves_the_next_onset_nasal_and_its_glide_in_the_next_syllable() {
    check_boundary("xiao3 niu2", "n", false);
    check_boundary("yi1 miao3", "m", false);
}
