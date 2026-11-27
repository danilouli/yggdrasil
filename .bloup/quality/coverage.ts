import { mkdtempSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import path from "node:path"
import { atomCoverage, type AtomCoverage } from "./atomCoverage.ts"
import { atomTarget } from "./atomTarget.ts"
import { logicAtoms } from "./logicAtoms.ts"
import { coverageCache, writeCoverageCache } from "./writeCoverageCache.ts"

// `npm run check:coverage`: every logic atom's own unit tests cover its entry.rs.
// Run after `bloup check traits`, which lists the atoms.
const root = process.cwd()
const work = mkdtempSync(path.join(tmpdir(), "ygg-coverage-"))
const results: AtomCoverage[] = []
try {
  for (const atom of logicAtoms(root)) {
    const target = atomTarget(root, atom)
    const result = target === undefined ? { atom, problem: `${atom}: not inside crates/<crate>/src/domains/` } : atomCoverage(root, target, path.join(work, "report.json"))
    console.log(`${result.problem === undefined ? "covered" : "UNDER  "} ${atom}`)
    results.push(result)
  }
} finally {
  rmSync(work, { recursive: true, force: true })
}
writeCoverageCache(root, results)
console.log(`\nper-atom report: ${coverageCache}`)
const problems = results.flatMap(({ problem }) => (problem === undefined ? [] : [problem]))
if (problems.length > 0) console.log(["", "-------", "ATOM COVERAGE FAILED", ...problems].join("\n"))
process.exitCode = problems.length > 0 ? 1 : 0
