use std::env;
use std::process::ExitCode;

use abi_decoder::{decode_hex, decode_static, parse_types};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let type_list = args.next().ok_or_else(usage)?;
    let payload = args.next().ok_or_else(usage)?;
    if args.next().is_some() {
        return Err(usage());
    }

    let types = parse_types(&type_list).map_err(|error| error.to_string())?;
    let data = decode_hex(&payload).map_err(|error| error.to_string())?;
    let values = decode_static(&types, &data).map_err(|error| error.to_string())?;

    for (ty, value) in types.iter().zip(values.iter()) {
        println!("{ty} = {value}");
    }
    Ok(())
}

fn usage() -> String {
    "usage: abidec <type[,type...]> <0x-data>".to_string()
}
