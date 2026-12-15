//! Repository rules that are cheaper to check than to remember. The checks are
//! the integration tests in `tests/policy.rs`, so `cargo test --workspace`
//! (`just test`, and CI's rust-test job) runs them. Each failure names the rule
//! it enforces and what to do instead.
