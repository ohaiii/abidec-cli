use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    EmptyInput,
    InvalidHex(char),
    OddHexLength(usize),
    InvalidType(String),
    InvalidDataLength { expected: usize, actual: usize },
    InvalidPadding(&'static str),
    InvalidBool(u8),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::EmptyInput => write!(f, "input is empty"),
            DecodeError::InvalidHex(ch) => write!(f, "invalid hex character: {ch}"),
            DecodeError::OddHexLength(len) => write!(f, "hex input has odd length: {len}"),
            DecodeError::InvalidType(name) => write!(f, "unsupported ABI type: {name}"),
            DecodeError::InvalidDataLength { expected, actual } => {
                write!(f, "expected {expected} data bytes, got {actual}")
            }
            DecodeError::InvalidPadding(kind) => write!(f, "non-zero padding for {kind}"),
            DecodeError::InvalidBool(byte) => write!(f, "invalid bool byte: {byte}"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiType {
    Uint256,
    Address,
    Bool,
    Bytes32,
}

impl fmt::Display for AbiType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            AbiType::Uint256 => "uint256",
            AbiType::Address => "address",
            AbiType::Bool => "bool",
            AbiType::Bytes32 => "bytes32",
        };
        write!(f, "{name}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodedValue {
    Uint256(String),
    Address(String),
    Bool(bool),
    Bytes32(String),
}

impl fmt::Display for DecodedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodedValue::Uint256(value) => write!(f, "{value}"),
            DecodedValue::Address(value) => write!(f, "{value}"),
            DecodedValue::Bool(value) => write!(f, "{value}"),
            DecodedValue::Bytes32(value) => write!(f, "0x{value}"),
        }
    }
}

pub fn parse_types(input: &str) -> Result<Vec<AbiType>, DecodeError> {
    if input.trim().is_empty() {
        return Err(DecodeError::EmptyInput);
    }
    input
        .split(',')
        .map(|part| parse_type(part.trim()))
        .collect()
}

fn parse_type(input: &str) -> Result<AbiType, DecodeError> {
    match input {
        "uint256" => Ok(AbiType::Uint256),
        "address" => Ok(AbiType::Address),
        "bool" => Ok(AbiType::Bool),
        "bytes32" => Ok(AbiType::Bytes32),
        other => Err(DecodeError::InvalidType(other.to_string())),
    }
}

pub fn decode_hex(input: &str) -> Result<Vec<u8>, DecodeError> {
    let raw = input.trim();
    let raw = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .unwrap_or(raw);
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    if raw.len() % 2 != 0 {
        return Err(DecodeError::OddHexLength(raw.len()));
    }
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut index = 0;
    while index < bytes.len() {
        let high = hex_value(bytes[index])
            .ok_or(DecodeError::InvalidHex(bytes[index] as char))?;
        let low = hex_value(bytes[index + 1])
            .ok_or(DecodeError::InvalidHex(bytes[index + 1] as char))?;
        out.push(high * 16 + low);
        index += 2;
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn decode_static(types: &[AbiType], data: &[u8]) -> Result<Vec<DecodedValue>, DecodeError> {
    let expected = types
        .len()
        .checked_mul(32)
        .ok_or(DecodeError::InvalidDataLength {
            expected: usize::MAX,
            actual: data.len(),
        })?;
    if data.len() != expected {
        return Err(DecodeError::InvalidDataLength {
            expected,
            actual: data.len(),
        });
    }

    let mut values = Vec::with_capacity(types.len());
    for (ty, word) in types.iter().zip(data.chunks_exact(32)) {
        let value = match ty {
            AbiType::Uint256 => DecodedValue::Uint256(u256_to_decimal(word)),
            AbiType::Address => {
                if word[..12].iter().any(|byte| *byte != 0) {
                    return Err(DecodeError::InvalidPadding("address"));
                }
                DecodedValue::Address(format!("0x{}", hex_encode(&word[12..])))
            }
            AbiType::Bool => {
                if word[..31].iter().any(|byte| *byte != 0) {
                    return Err(DecodeError::InvalidPadding("bool"));
                }
                match word[31] {
                    0 => DecodedValue::Bool(false),
                    1 => DecodedValue::Bool(true),
                    other => return Err(DecodeError::InvalidBool(other)),
                }
            }
            AbiType::Bytes32 => DecodedValue::Bytes32(hex_encode(word)),
        };
        values.push(value);
    }
    Ok(values)
}

fn u256_to_decimal(word: &[u8]) -> String {
    let mut current = word.to_vec();
    let mut digits = Vec::with_capacity(78);
    loop {
        let mut remainder = 0u32;
        let mut all_zero = true;
        for byte in current.iter_mut() {
            let value = remainder * 256 + u32::from(*byte);
            *byte = (value / 10) as u8;
            remainder = value % 10;
            if *byte != 0 {
                all_zero = false;
            }
        }
        digits.push(b'0' + remainder as u8);
        if all_zero {
            break;
        }
    }
    digits.reverse();
    String::from_utf8(digits).expect("decimal digits are valid utf8")
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
