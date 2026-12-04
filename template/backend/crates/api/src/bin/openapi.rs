//! Prints the OpenAPI spec. `just gen-api` turns it into the typed Angular client.

use std::io::Write;

fn main() -> std::io::Result<()> {
    let json = api::openapi()
        .to_pretty_json()
        .map_err(std::io::Error::other)?;
    std::io::stdout().write_all(json.as_bytes())
}
