

# Contributing to DecentClang

Thank you for your interest in contributing.

This project is structured as a multi-phase compiler pipeline. Contributions should respect phase isolation and avoid cross-layer leakage.

---

## Architecture Principles

Before contributing, understand these invariants:

1. Each crate represents a distinct compilation phase.
2. IR layers must not depend on later phases.
3. No shared mutable global state.
4. Diagnostics must remain deterministic.
5. Public APIs should be minimal and explicit.

If a change breaks phase boundaries, it likely needs redesign.

---

## Contribution Types

### Good Contributions

* New language features implemented phase-by-phase
* Improved diagnostics
* New IR optimizations
* Code generation extensions
* Test coverage expansion
* Performance profiling improvements
* CLI improvements that maintain determinism

### Avoid

* Cross-crate circular dependencies
* Introducing hidden global state
* Tight coupling between AST and backend
* UI abstractions that do not improve compiler design
* Large refactors without design discussion

---

## Workflow

1. Fork the repository.
2. Create a feature branch.
3. Ensure:

```bash
cargo fmt
cargo clippy --workspace -- -D warnings
cargo test --workspace
```

4. Submit a pull request with:

   * Clear description
   * Motivation
   * Design explanation (if architectural)

---

## Coding Standards

* Follow Rust idioms.
* Prefer explicit types over inference in IR layers.
* Avoid unnecessary cloning.
* Keep error types structured and precise.
* Use small focused modules.

---

## Testing

Every new feature should include:

* Positive case
* Negative case (error path)
* Edge case

Tests should be deterministic and not depend on system state.

---

## Design Discussions

If proposing:

* New IR layer
* Optimization pass
* Type system change
* Calling convention change

Open an issue first with:

* Problem description
* Proposed design
* Tradeoffs
* Alternatives considered

---

## Long-Term Goals

* Cleaner SSA-style IR
* Deterministic object emission
* Optional optimization passes
* Structured JSON diagnostics mode
* Test harness for golden output comparison

---

## Code of Conduct

Be constructive, concise, and technical.
This project values clarity over cleverness.
