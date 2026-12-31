# is-hexadecimal-port

Rust port of [is-hexadecimal 2.0.1](https://github.com/wooorm/is-hexadecimal/tree/b178db912b2873e9562aa74726f53c91923fbf58).
Use `is_hexadecimal` for the first character of a UTF-8 string and
`is_hexadecimal_code` for a numeric input. The numeric function preserves
the original range comparisons, including fractional values within a range.

Run `cargo test --locked --offline`. See [LICENSE](LICENSE) for attribution.
