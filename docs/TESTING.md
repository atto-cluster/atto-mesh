# Testing

This repo is qualified by a Rust contract model plus an Atto fixture, per
the mandatory language policy in README.md: Rust and Atto are the only
implementation and testing languages, negative cases are required, skipped
cases never count as passing, and runs record exact revisions and outcomes.

## How to run

```bash
cargo test --all-targets
```

The CI contract workflow (`.github/workflows/contract.yml`) runs the same
command on every push and pull request.

## Rust contract model — `tests/model.rs`

A std-only model of the mesh contract: route establishment, stale-route
invalidation, bidirectional peer discovery and hop budgets. Each rule
carries a positive and a negative case:

- `a_route_is_established_before_use` — traffic never flows optimistically.
- `stale_routes_are_invalidated` — a failed link drops its routes.
- `peer_discovery_is_bidirectional` — both sides know the link.
- `hop_budgets_bound_forwarding` — a message dies at its budget.

Seeded tests use a deterministic LCG so a failure is replayable from the
same seed.

## Atto fixture — `atto/mesh.atto`

The same rules expressed in Atto. Marked NOT_EXECUTED: the Atto backend
for this repo is not yet verified, so the fixture is a written contract,
not a passing test, until a backend runs it. Outcomes will be recorded
here with the exact revision.

## Qualification areas

Derived from the README mission: peer discovery, route management and
bounded forwarding in a peer mesh. Covered today by the cases above;
partition healing and route re-establishment are tracked as an issue.