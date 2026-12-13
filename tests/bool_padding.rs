use abi_decoder::{decode_hex, decode_static, AbiType, DecodeError};

#[test]
fn rejects_non_zero_bool_padding() {
    let payload = format!("0x01{}", "0".repeat(62));
    let data = decode_hex(&payload).unwrap();
    let error = decode_static(&[AbiType::Bool], &data).unwrap_err();
    assert_eq!(error, DecodeError::InvalidPadding("bool"));
}
