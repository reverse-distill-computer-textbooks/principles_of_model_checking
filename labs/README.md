# Bounded probabilistic reachability

The Python and Rust examples use a finite sensor retry controller. An action supplies exactly two equally likely successors (possibly the same). The controller chooses the action, then a fair coin chooses the successor. This is a teaching subset of Chapter 10: finite horizon, no fairness filtering, no general distribution support, and no TCTL or unbounded PCTL solver.

```sh
python3 labs/bounded_probability.py > /tmp/baier-python.txt
rustc --edition=2021 labs/bounded_probability.rs -o /tmp/baier-lab
/tmp/baier-lab > /tmp/baier-rust.txt
diff -u /tmp/baier-python.txt /tmp/baier-rust.txt
```

Both implementations compare integer hit counts. At horizon h, each count has denominator 2^h. A target node starts with all outcome words qualifying; other states sum its two successor counts from the preceding horizon, then minimize or maximize across available actions. This recurrence is exact here because the finite time/state pair is a sufficient statistic for the remaining reachability decision. Use small horizons; the Rust teaching representation stores counts in 64 bits.

The independent oracle enumerates complete binary outcome words and replays fixed policies, rather than applying the recurrence again. Tests cover 1,215 DTMC start/horizon/edge combinations across 81 two-nontarget-state chains and one target. They also exhaustively compare time-dependent deterministic policy tables on two small nondeterministic models through horizon four. These tests do not establish a theorem about arbitrary long-horizon or general timed models.

Expected main exercise: a fair retry hits within three attempts with probability 7/8. With a separate stall action, its minimum is zero and its maximum is still 7/8.

## Source map

- Christel Baier and Joost-Pieter Katoen, *Principles of Model Checking*, The MIT Press (April 25, 2008), ISBN 9780262026499. [Publisher](https://mitpress.mit.edu/9780262026499/principles-of-model-checking/).
- [Library of Congress catalog contents](https://catdir.loc.gov/catdir/toc/ecip0727/2007037603.html). This prepublication contents record preserves the section order; printed page numbers can differ. Chapters 1–10 use the final edition’s order. The chapter headings, prose, checks and code in this repo are independent.
- This guide is not the separate book *Model Checking* by Clarke, Grumberg and Peled and does not use that book’s chapter numbering.
