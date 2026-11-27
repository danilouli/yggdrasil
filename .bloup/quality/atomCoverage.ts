import { spawnSync } from "node:child_process"
import { readFileSync } from "node:fs"
import path from "node:path"
import { limits } from "../limits.ts"
import type { AtomTarget } from "./atomTarget.ts"
import { fileCoverage, meets, type FileCoverage } from "./fileCoverage.ts"

// One atom's result: its numbers when its tests ran, and a problem when it misses the threshold.
export type AtomCoverage = { atom: string; coverage?: FileCoverage; problem?: string }

function describe(coverage: FileCoverage): string {
  const { lines, regions, uncoveredLines } = coverage
  const where = uncoveredLines.length > 0 ? `, not run: line ${uncoveredLines.join(", ")}` : ""
  return `lines ${lines.covered}/${lines.count}, regions ${regions.covered}/${regions.count}${where}`
}

// Runs one atom's unit tests alone, and measures how much of its entry.rs they run.
export function atomCoverage(root: string, target: AtomTarget, reportFile: string): AtomCoverage {
  const { atom } = target
  const args = ["llvm-cov", "-p", target.crate, "--json", "--output-path", reportFile, "--", target.filter]
  const run = spawnSync("cargo", args, { cwd: root, encoding: "utf8" })
  if (run.status !== 0) return { atom, problem: `${atom}: cargo ${args.join(" ")} failed\n${run.stderr}` }
  const coverage = fileCoverage(readFileSync(reportFile, "utf8"), path.join(root, target.entry))
  if (coverage === undefined) return { atom, problem: `${target.entry}: no unit test ran it` }
  if (meets(coverage, limits.atomCoverage)) return { atom, coverage }
  const see = `see: cargo llvm-cov -p ${target.crate} --text -- ${target.filter}`
  return { atom, coverage, problem: `${target.entry}: under ${limits.atomCoverage}% (${describe(coverage)})\n  ${see}` }
}
