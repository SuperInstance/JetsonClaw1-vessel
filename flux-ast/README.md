# flux-ast

**Universal Constraint AST — single source of truth for constraint semantics.**

The aim is that every downstream representation (GUARD DSL, FLUX-C bytecode, TLA+, Coq, SystemVerilog, Python) is generated from this tree. This crate is the tree and its queries; it contains no parser and no generators.

## Why This Exists

Without a universal AST, constraints expressed in different languages can diverge:
- GUARD says `range(0, 150)` but FLUX encodes as `BITMASK_RANGE 0 150` — what if 150 overflows 8-bit operands?
- TLA+ says `vel ≤ 300` but Coq says `vel < 301` — off-by-one between formal models
- Python uses float, SystemVerilog uses fixed-point — test passes in simulation, fails on hardware

A shared AST is the place to prevent these: each generator would read the same definition. Those generators are not part of this crate.

## AST Node Types

| Node | Semantics | Severity |
|------|-----------|----------|
| `BoundNode` | `lower ≤ signal ≤ upper` | HARD/SOFT/DEFAULT |
| `DeltaNode` | `|signal[t] - signal[t-w]| ≤ max_delta` | HARD/SOFT/DEFAULT |
| `RelationNode` | `relation(signal_a, signal_b)` | HARD/SOFT/DEFAULT |
| `ConfidenceNode` | `signal.confidence ≥ threshold` | HARD/SOFT/DEFAULT |
| `SemanticNode` | `signal.class ∈ allowed_classes` | HARD/SOFT/DEFAULT |
| `DelegateNode` | Agent A delegates constraint to Agent B | Protocol: Sync/Async/CoIterate |
| `CoIterateNode` | Multiple agents solve shared constraints | Convergence + conflict resolution |

Plus logical combinators: `And`, `Or`, `Not`, `Implies`

## Usage

```rust
use flux_ast::*;

let constraint = ConstraintNode::And(vec![
    ConstraintNode::Bound(BoundNode {
        signal: SignalRef::local("velocity"),
        lower: Value::Integer(0),
        upper: Value::Integer(300),
        severity: Severity::Hard,
    }),
    ConstraintNode::Delta(DeltaNode {
        signal: SignalRef::local("velocity"),
        max_delta: Value::Integer(15),
        window: Window::PerFrame,
        severity: Severity::Hard,
    }),
]);

// Queries over the whole tree
assert_eq!(constraint.leaf_count(), 2);
assert_eq!(constraint.max_severity(), Severity::Hard);
```

## Install

```sh
cargo add flux-ast
```

## Version history

- **0.2.0** — see `CHANGELOG.md`; release dates: see crates.io.

## License

MIT
