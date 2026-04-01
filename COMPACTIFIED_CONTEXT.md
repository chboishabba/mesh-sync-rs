# Compactified Context

## 2026-04-01

- Context source: sibling `zos-server` documentation alignment plus canonical chat archive lookups already recorded in that repo.
- Main repo-facing decision carried here: `SL` remains the truth and promotion boundary; `ZOS` is governed semantic state over promoted facts; peer sync and replay transport must not be described as semantic-promotion authority.
- Position in the project:
  - `zos-server` is the current bounded peer-sync and artifact-convergence runtime
  - `libp2p` is the canonical peer transport/discovery substrate inside `zos-server`
  - `mesh-sync-rs` is a narrow HTTP mesh-log sync worker that cooperates through `/mesh/peers` and `/mesh/logs`
- Current implication for this repo: describe it as a compatibility-sidecar or external client, not as a competitor to `libp2p` and not as the canonical sync engine.
- Current code facts:
  - local API base URL is hardcoded to `http://127.0.0.1:7780`
  - peer discovery is HTTP-based through `/mesh/peers`
  - replication is opaque JSON log pull/push through `/mesh/logs`
  - optional Supabase mirroring exists via `~/.solfunmeme/supabase-anon-key`
