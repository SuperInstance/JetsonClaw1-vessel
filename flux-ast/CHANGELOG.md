# Changelog

## 0.2.0
- `max_severity`, `leaf_count`, `is_distributed` and `has_temporal` now look inside delegation and co-iteration, and no longer recurse.
- A remote signal in any constraint counts as distributed; a rate-of-change constraint counts as temporal.
- New `nodes()` iterator.
- Licence is MIT.
- The 0.1.1 entry below mentions a parser; this crate has none.

## 0.1.1 — 2026-05-04
- Parser rewrite: improved error recovery and span tracking
- Better diagnostic messages for malformed constraint trees
- Performance improvements for deep AST traversal

## 0.1.0 — 2026-04-28
- Initial release: universal constraint AST
