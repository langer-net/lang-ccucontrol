# lang-ccucontrol
Project for HomeMatic

## Testing against a simulated CCU

[godevccu](https://github.com/SukramJ/godevccu) simulates a HomeMatic CCU
(XML-RPC, JSON-RPC at `/api/homematic.cgi`, and a scenario control API) as a
single static binary. It is not committed: `tools/godevccu` downloads the
pinned release for your OS and architecture into `target/tools/` on first use,
verifies its sha256, and then runs it with your arguments. First use needs
network access; later runs reuse the cached binary.

```sh
tools/godevccu -help      # list all flags
tools/godevccu -mode openccu -xml-rpc-port 2001 -json-rpc-port 8080 \
    -password secret -defaults
```

Tests use the `lang-devccu` fixture, which starts godevccu on system-picked
ports and stops it on drop:

```toml
[dev-dependencies]
lang-devccu.workspace = true
```

```rust
let ccu = lang_devccu::DevCcu::start(&["HmIP-SWSD"])?;
// ccu.xml_rpc(), ccu.json_rpc(), ccu.control() are the bound addresses;
// JSON-RPC logs in with lang_devccu::USERNAME / lang_devccu::PASSWORD.
```

To bump godevccu, edit `VERSION` and the four checksums at the top of
`tools/godevccu`; nothing else pins the version.
