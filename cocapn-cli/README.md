# cocapn-cli

**Fleet CLI theme — The Abyssal Terminal aesthetic.**

Consistent output formatting for Cocapn fleet tools. Dark background, cyan tags and a set of colour constants. Standardized `[TAG  ]` prefix format for agent-parseable output.

## Output Format

```text
[PLATO] ████████████████████ 100% | 12.4s
[VALID] 0 hallucination markers | 5,447 tiles checked
[ASK  ] 3 matches for "grammar engine" in 464 domains
[RANK ] compressed_sensing: 0.937 🏆
```

## Fleet Tags

```rust
use cocapn_cli::tags;

println!("{} 5,447 tiles imported", tags::plato());
println!("{} 0 hallucination markers", tags::valid());
```

## Tables and progress

```rust
use cocapn_cli::{comparison_table, progress, tags};

let table = comparison_table(&["Tool", "Tiles"], &[vec!["plato".into(), "5447".into()]]);
println!("{table}");
println!("{}", progress(&tags::plato(), 3, 5, "importing"));
```

Version 0.1.0 had a `safe_tops_w_table` function with fixed ratings for named
chips. No source or calculation backed the figures, so it was removed.

## License

MIT
