// Ceilings every Rust source file is held to. Function-level ceilings live in clippy.toml.
// atomCoverage: the percentage of lines and of regions of each logic atom's entry.rs
// that its own unit_test.rs must run.
export const limits = { maxLines: 120, atomCoverage: 100 } as const
