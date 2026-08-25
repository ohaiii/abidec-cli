# abidec-cli

Static Ethereum ABI return-data decoder written with the Rust standard library. It accepts a comma-separated list of static types and a hex payload, then prints one decoded value per line.

Supported types: `uint256`, `address`, `bool`, and `bytes32`.

```sh
cargo run -- uint256,address 0x00000000000000000000000000000000000000000000000000000000000000010000000000000000000000000000000000000000000000000000000000000002
```

The command prints `uint256 = 1` followed by the decoded address.
