# Start here

Read the four volumes as a record of changing engineering bets. Early work made search, parsing, and inference explicit. Later volumes looked harder at what expert knowledge costs to encode, how systems learn, and where separate forms of knowledge fail to connect.

![Four stages of a symbolic system](images/symbolic-cycle.svg)

## Search lab

A route with fewer edges can have a higher total cost. The [uniform-cost search experiment](examples/search.md) illustrates ordering a frontier by accumulated cost and checking the resulting optimal costs against a separate oracle.

[Python search](examples/search.py) · [Rust search](examples/search.rs)

## Chart lab

The [grammar recognizer](examples/chart.md) reuses results for contiguous substrings to recognize matching blocks of two symbols. It makes the difference between deriving a string and interpreting it concrete.

[Python chart](examples/chart.py) · [Rust chart](examples/chart.rs)

## What to compare

- Compare [search](chapters/02.md) with [natural language](chapters/04.md): both explore alternatives, but a parser can share work over spans.
- Compare [knowledge representation](chapters/03.md) with the later volume’s case studies. For each system, ask which assumptions made it tractable and what would break if the domain changed.
- Personal or medical examples in this guide are historical context, not advice or assessments.
