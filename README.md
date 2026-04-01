# mesh-sync-rs

`mesh-sync-rs` is a small HTTP-based mesh log sync worker. It is not a transport stack and it is not a replacement for `libp2p`.

## What It Does

- Reads local JSON logs from `~/.solfunmeme/mesh-logs/`
- Fetches peers from `http://127.0.0.1:7780/mesh/peers`
- Pulls peer logs from `GET /mesh/logs`
- Pushes local logs to peers with `POST /mesh/logs`
- Optionally mirrors local logs into Supabase when `~/.solfunmeme/supabase-anon-key` exists

The implementation lives in [src/main.rs](./src/main.rs).

## Project Position

Within the broader project, the useful way to think about this binary is:

- `SL`: truth and promotion boundary
- `ZOS`: governed semantic state over promoted facts
- `zos-server`: current bounded peer-sync and artifact-convergence runtime
- `libp2p`: canonical peer transport and discovery substrate inside `zos-server`
- `mesh-sync-rs`: compatibility worker that syncs opaque JSON mesh logs over HTTP

That means `mesh-sync-rs` sits beside the main sync path, not underneath it and not above it as an authority layer.

## Relationship To `zos-server`

`mesh-sync-rs` currently cooperates with `zos-server` through the HTTP compatibility shim exposed by `zos-server serve`:

- `GET /mesh/peers`
- `GET /mesh/logs`
- `POST /mesh/logs`

This is a quick-cooperation path only.

The canonical sync path remains:

- coordinator logic in `zos-server`
- transport wiring through the libp2p bridge
- bounded replay and reconciliation over typed inventory identities

So the intended division is:

- `zos-server`: canonical sync state machine
- `libp2p`: real peer transport/discovery
- `mesh-sync-rs`: external HTTP poll/push client for mesh-log compatibility

## What It Is Not

- Not a semantic-promotion engine
- Not a truth authority
- Not a replacement for the `SL -> ZOS` boundary
- Not the canonical peer transport for the broader stack
- Not currently integrated into typed `ZosNode` inventory or `SyncWireMessage` semantics

## Running

Build and run locally:

```bash
cargo run
```

The binary expects a local service at `http://127.0.0.1:7780`, which can be satisfied by the `zos-server` compatibility shim.

## Current Limitations

- Local API base URL is hardcoded to `http://127.0.0.1:7780`
- Peer addresses are normalized as bare host values and then re-expanded to `http://<host>:7780`
- Mesh logs are opaque JSON payloads, not typed sync inventory
- No dedupe or canonical merge policy beyond file-level local loading and push/pull behavior
- Supabase mirroring is best-effort and optional
