use super::*;

#[test]
fn given_valid_bytes_when_try_from_then_returns_matching_flags() {
    let good_flag: Result<ConfidenceFlag, u8> = ConfidenceFlag::try_from(b'1');
    let bad_flag: Result<ConfidenceFlag, u8> = ConfidenceFlag::try_from(b'0');
    let unknown_flag: Result<ConfidenceFlag, u8> = ConfidenceFlag::try_from(b'X');

    assert_eq!(good_flag, Ok(ConfidenceFlag::GOOD));
    assert_eq!(bad_flag, Ok(ConfidenceFlag::BAD));
    assert_eq!(unknown_flag, Ok(ConfidenceFlag::UNKNOWN));
}

#[test]
fn given_invalid_byte_when_try_from_then_returns_byte_as_error() {
    let invalid_flag: Result<ConfidenceFlag, u8> = ConfidenceFlag::try_from(b'2');

    assert_eq!(invalid_flag, Err(b'2'));
}

#[test]
fn given_each_flag_when_as_bool_then_maps_to_optional_bool() {
    let good_value: Option<bool> = ConfidenceFlag::GOOD.as_bool();
    let bad_value: Option<bool> = ConfidenceFlag::BAD.as_bool();
    let unknown_value: Option<bool> = ConfidenceFlag::UNKNOWN.as_bool();

    assert_eq!(good_value, Some(true));
    assert_eq!(bad_value, Some(false));
    assert_eq!(unknown_value, None);
}

#[test]
fn given_valid_flags_when_parse_flags_then_returns_array() {
    let parsed_flags: Option<[ConfidenceFlag; 2]> = parse_flags::<2>("1X");

    assert_eq!(
        parsed_flags,
        Some([ConfidenceFlag::GOOD, ConfidenceFlag::UNKNOWN])
    );
}

#[test]
fn given_too_few_flags_when_parse_flags_then_returns_none() {
    let parsed_flags: Option<[ConfidenceFlag; 2]> = parse_flags::<2>("1");

    assert_eq!(parsed_flags, None);
}

#[test]
fn given_too_many_flags_when_parse_flags_then_returns_none() {
    let parsed_flags: Option<[ConfidenceFlag; 2]> = parse_flags::<2>("111");

    assert_eq!(parsed_flags, None);
}

#[test]
fn given_invalid_flag_when_parse_flags_then_returns_none() {
    let parsed_flags: Option<[ConfidenceFlag; 2]> = parse_flags::<2>("1Z");

    assert_eq!(parsed_flags, None);
}
