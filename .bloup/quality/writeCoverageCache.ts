import { mkdirSync, writeFileSync } from "node:fs"
import path from "node:path"
import { limits } from "../limits.ts"
import type { AtomCoverage } from "./atomCoverage.ts"

// The last run's per-atom numbers, next to bloup's traits.json, so they can be read without a rerun.
export const coverageCache = ".bloup/.cache/coverage.json"

export function writeCoverageCache(root: string, results: AtomCoverage[]): void {
  const file = path.join(root, coverageCache)
  mkdirSync(path.dirname(file), { recursive: true })
  const atoms = results.map(({ atom, coverage, problem }) => ({ atom, passed: problem === undefined, ...coverage, problem }))
  const report = { generatedAt: new Date().toISOString(), minimum: limits.atomCoverage, atoms }
  writeFileSync(file, `${JSON.stringify(report, undefined, 2)}\n`)
}
