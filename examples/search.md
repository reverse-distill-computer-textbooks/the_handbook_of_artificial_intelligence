# Uniform-cost search on a weighted puzzle

A tabletop puzzle has positions 0, 1 and 2. Moving directly from 0 to 2 costs nine tokens. The bridge via position 1 costs two tokens plus three. Breadth-first search minimizes moves; uniform-cost search minimizes tokens. Each queue item carries total cost so far. Discard outdated items and accept a goal only when it is removed as the cheapest current item, not when first discovered. Nonnegative costs make that stopping rule sound. These are small finite graphs, not general integer-overflow-safe library implementations.

[Python](search.py) · [Rust](search.rs)

```sh
python3 examples/search.py
rustc --edition=2021 examples/search.rs -o /tmp/handbook-search
/tmp/handbook-search
rustc --edition=2021 --test examples/search.rs -o /tmp/handbook-search-test
/tmp/handbook-search-test
```

Both executable examples print:

```text
oracle comparisons: 65536
cheapest route cost: 5
```

The independent Floyd–Warshall oracle allows each vertex as an intermediate in turn, using no queue or early goal stop. Its sentinel 100 exceeds every simple path cost in these four-vertex graphs. We compare all 16 ordered endpoint pairs on each subset of the 12 possible non-loop directed edges; the fixed edge weights include zero, and the checks include disconnected cases.

**Try it:** What happens if you add a zero-cost edge returning from 1 to 0? Equal-cost paths do not trigger updates, so the search still terminates and returns five.
