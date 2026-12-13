# Chart lab: recognizing nested structure

The language contains one or more a's followed by the same number of b's. Put a symbol in a chart cell if it can derive the contiguous substring for that cell. For a binary grammar rule, try each split and require both children in the correct adjacent cells. This is recognition only: keeping backpointers would let you reconstruct a parse tree.

[Python](chart.py) · [Rust](chart.rs)

```sh
python3 examples/chart.py
rustc --edition=2021 examples/chart.rs -o /tmp/handbook-chart
/tmp/handbook-chart
rustc --edition=2021 --test examples/chart.rs -o /tmp/handbook-chart-test
/tmp/handbook-chart-test
```

```text
checked 2047 strings
aaabbb: true; aababb: false
```

The base rule is S → A B with A → a and B → b. The recursion S → A X, X → S B wraps a previously accepted string in a matching pair. The chart runs in cubic time in the input length for this fixed grammar. The test independently checks every binary word of length zero through ten, and a nonalphabet fixture. Our direct comparison oracle relies on this particular language; the chart itself does not need equal-block knowledge.
