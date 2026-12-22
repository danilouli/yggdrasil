import path from "node:path"
import type { GetTraits, ScopeCheck } from "@bloupdev/core"
import { applied } from "../traits/applicability.ts"

const crateSource = /^crates\/(?:[a-z]+\/[a-z0-9-]+)\/src\/(.+)$/
const declaredEntries = new Set(["lib.rs", "main.rs"])
const ignored = "__ignored__"

function holdsATrait(getTraits: GetTraits, file: string): boolean {
  return [...getTraits(file)].some(([name, match]) => name !== ignored && match[0])
}

// Why a path is not an atom, from the shapes that applied there but did not hold.
function reasons(getTraits: GetTraits, target: string): string[] {
  const reasons: string[] = []
  for (const [name, match] of getTraits(target)) {
    if (name === ignored || match[0] || !applied(match[1])) continue
    reasons.push(...match[2].map((problem) => `  ${name}: ${problem}`))
  }
  return reasons
}

function sourceProblem(getTraits: GetTraits, file: string): string | undefined {
  const inCrate = crateSource.exec(file)
  if (inCrate === null) return `${file}: Rust sources live in crates/<family>/<name>/src/`
  if (declaredEntries.has(inCrate[1] ?? "") || holdsATrait(getTraits, file)) return undefined
  return `${file}: not part of an atom`
}

// Every .rs file is a declared crate entry (src/lib.rs, src/main.rs) or part of an atom.
export const rustSources: ScopeCheck = ({ paths, getTraits }) => {
  const problems: string[] = []
  const explained = new Set<string>()
  for (const entry of paths) {
    if (entry.type !== "file" || !entry.path.endsWith(".rs")) continue
    const problem = sourceProblem(getTraits, entry.path)
    if (problem === undefined) continue
    problems.push(problem, ...reasons(getTraits, entry.path))
    const folder = path.dirname(entry.path)
    if (explained.has(folder)) continue
    explained.add(folder)
    problems.push(...reasons(getTraits, folder))
  }
  return problems.length === 0 ? [true] : [false, problems]
}
