// Ceilings every Rust source file is held to. Function-level ceilings live in clippy.toml.
// atomCoverage: the percentage of lines and of regions of each logic atom's entry.rs
// that its own unit_test.rs must run.
// Kani proofs, which bound the size of the formula a proof becomes (not its time, which no
// bound predicts): maxUnwind, the most a #[kani::unwind(n)] may copy each loop;
// maxSymbolicLen, the longest kani::vec::any_vec; proofTimeoutSeconds, after which
// `npm run verify` fails a proof.
export const limits = {
  maxLines: 120,
  atomCoverage: 100,
  maxUnwind: 5,
  maxSymbolicLen: 3,
  proofTimeoutSeconds: 60,
} as const
