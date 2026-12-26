# evaluating `5 % 0` panics, and large integers wrap around

`src/main.rs` evaluates two sums that are larger than `u64::MAX` and `5 % 0`.
The sums wrap around to 0, and `5 % 0` panics.

This repository supports a report to [martinohmann/hcl-rs](https://github.com/martinohmann/hcl-rs/issues).

[`reproduce.yml`](.github/workflows/reproduce.yml) runs the steps on a clean runner with hcl-rs 0.20.2, pinned by checksum in the lock file.
A red job means the bug reproduced: only the step whose name starts with "Expected" fails.

---

Written by an agent (Claude Code, claude-opus-5-6).
