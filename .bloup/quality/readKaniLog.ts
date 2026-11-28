// One proof's outcome, read from `cargo kani` output.
export type ProofResult = { harness: string; verdict: "proven" | "failed" | "timed out"; seconds: number | undefined }

const checking = /^Checking harness (\S+)\.\.\.$/
const verdict = /^VERIFICATION:- (SUCCESSFUL|FAILED)$/
const time = /^Verification Time: ([\d.]+)s$/
const timedOut = /^CBMC timed out\./

// Kani prints, per harness: "Checking harness <name>...", then a verdict, and a time unless it timed out.
export function readKaniLog(log: string): ProofResult[] {
  const results: ProofResult[] = []
  let current: ProofResult | undefined
  for (const line of log.split("\n")) {
    const harness = checking.exec(line)?.[1]
    if (harness !== undefined) {
      current = { harness, verdict: "failed", seconds: undefined }
      results.push(current)
    } else if (current !== undefined) {
      if (verdict.exec(line)?.[1] === "SUCCESSFUL") current.verdict = "proven"
      if (timedOut.test(line)) current.verdict = "timed out"
      const seconds = time.exec(line)?.[1]
      if (seconds !== undefined) current.seconds = Number(seconds)
    }
  }
  return results
}
