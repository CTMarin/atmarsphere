use super::*;

#[test]
fn given_two_flags_when_from_str_then_assigns_oscillator_and_shadow_effect_in_order() {
    let parsed_confidence: Result<PressureConfidence, AtmarsphereError> = "01".parse();

    let confidence: PressureConfidence = parsed_confidence.unwrap();

    assert_eq!(confidence.oscillator, ConfidenceFlag::BAD);
    assert_eq!(confidence.shadow_effect, ConfidenceFlag::GOOD);
}

#[test]
fn given_missing_marker_when_from_str_then_returns_invalid_confidence_level() {
    let parsed_confidence: Result<PressureConfidence, AtmarsphereError> = "-999.00".parse();

    assert!(matches!(
        parsed_confidence,
        Err(AtmarsphereError::InvalidConfidenceLevel(_))
    ));
}

#[test]
fn given_all_flags_good_when_all_good_then_returns_true() {
    let confidence: PressureConfidence = "11".parse().unwrap();

    let is_all_good: bool = confidence.all_good();

    assert!(is_all_good);
}

#[test]
fn given_one_bad_flag_when_all_good_then_returns_false() {
    let confidence: PressureConfidence = "10".parse().unwrap();

    let is_all_good: bool = confidence.all_good();

    assert!(!is_all_good);
}
