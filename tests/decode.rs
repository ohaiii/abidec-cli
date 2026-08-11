use abi_decoder::{decode_hex, decode_static, parse_types, AbiType, DecodeError, DecodedValue};

fn hex_word(last_byte: u8) -> String {
    format!("0x{}{:02x}", "0".repeat(62), last_byte)
}

#[test]
fn parses_supported_types() {
    let types = parse_types("uint256,address,bool,bytes32").unwrap();
    assert_eq!(
        types,
        vec![
            AbiType::Uint256,
            AbiType::Address,
            AbiType::Bool,
            AbiType::Bytes32
        ]
    );
}

#[test]
fn rejects_unknown_type() {
    let error = parse_types("uint256,wat").unwrap_err();
    assert_eq!(error, DecodeError::InvalidType("wat".to_string()));
}

#[test]
fn rejects_empty_type_list() {
    let error = parse_types("   ").unwrap_err();
    assert_eq!(error, DecodeError::EmptyInput);
}

#[test]
fn decodes_hex_prefixes() {
    assert_eq!(decode_hex("0x0aFF").unwrap(), vec![0x0a, 0xff]);
    assert_eq!(decode_hex("0X0a").unwrap(), vec![0x0a]);
}

#[test]
fn rejects_bad_hex() {
    assert_eq!(decode_hex("0x0").unwrap_err(), DecodeError::OddHexLength(1));
    assert_eq!(decode_hex("0xzz").unwrap_err(), DecodeError::InvalidHex('z'));
}

#[test]
fn decodes_uint256_one() {
    let data = decode_hex(&hex_word(1)).unwrap();
    let values = decode_static(&[AbiType::Uint256], &data).unwrap();
    assert_eq!(values, vec![DecodedValue::Uint256("1".to_string())]);
}

#[test]
fn decodes_uint256_256() {
    let payload = format!("0x{}{}", "0".repeat(60), "0100");
    let data = decode_hex(&payload).unwrap();
    let values = decode_static(&[AbiType::Uint256], &data).unwrap();
    assert_eq!(values, vec![DecodedValue::Uint256("256".to_string())]);
}

#[test]
fn decodes_address() {
    let address = "ab".repeat(20);
    let payload = format!("0x{}{}", "0".repeat(24), address);
    let data = decode_hex(&payload).unwrap();
    let values = decode_static(&[AbiType::Address], &data).unwrap();
    assert_eq!(
        values,
        vec![DecodedValue::Address(format!("0x{}", "ab".repeat(20)))]
    );
}

#[test]
fn decodes_bool_true() {
    let data = decode_hex(&hex_word(1)).unwrap();
    let values = decode_static(&[AbiType::Bool], &data).unwrap();
    assert_eq!(values, vec![DecodedValue::Bool(true)]);
}

#[test]
fn rejects_invalid_bool() {
    let data = decode_hex(&hex_word(2)).unwrap();
    let error = decode_static(&[AbiType::Bool], &data).unwrap_err();
    assert_eq!(error, DecodeError::InvalidBool(2));
}

#[test]
fn rejects_address_padding() {
    let payload = format!("0x01{}{}", "0".repeat(22), "ab".repeat(20));
    let data = decode_hex(&payload).unwrap();
    let error = decode_static(&[AbiType::Address], &data).unwrap_err();
    assert_eq!(error, DecodeError::InvalidPadding("address"));
}

#[test]
fn decodes_bytes32() {
    let payload = format!("0x{}", "11".repeat(32));
    let data = decode_hex(&payload).unwrap();
    let values = decode_static(&[AbiType::Bytes32], &data).unwrap();
    assert_eq!(values, vec![DecodedValue::Bytes32("11".repeat(32))]);
}

#[test]
fn rejects_short_payload() {
    let error = decode_static(&[AbiType::Uint256], &[]).unwrap_err();
    assert_eq!(
        error,
        DecodeError::InvalidDataLength {
            expected: 32,
            actual: 0
        }
    );
}
