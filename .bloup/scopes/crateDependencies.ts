import { readFileSync } from "node:fs"
import path from "node:path"
import type { ScopeCheck } from "@bloupdev/core"
import { devOnly, families, familyOf, type Family } from "../families.ts"
import { readManifest, type Manifest } from "./readManifest.ts"

type Crate = { dir: string; family: Family; manifest: Manifest }

const crateManifest = /^crates\/.+\/Cargo\.toml$/

function dependencyProblem(crate: Crate, dependency: string, crates: ReadonlyMap<string, Crate>): string | undefined {
  const rule = families[crate.family]
  const target = crates.get(dependency)
  if (target !== undefined) {
    if (rule.internal.includes(target.family)) return undefined
    return `${crate.dir}: ${crate.family} may not depend on ${target.family} (${dependency})`
  }
  if (rule.external === "any" || rule.external.includes(dependency)) return undefined
  return `${crate.dir}: ${crate.family} may not depend on the external crate ${dependency}`
}

// Tests may use what the crate may use, the dev-only families, and any external crate.
function devDependencyProblem(crate: Crate, dependency: string, crates: ReadonlyMap<string, Crate>): string | undefined {
  const target = crates.get(dependency)
  if (target === undefined) return undefined
  if (families[crate.family].internal.includes(target.family) || devOnly.includes(target.family)) return undefined
  return `${crate.dir}: ${crate.family} tests may not depend on ${target.family} (${dependency})`
}

// Every crate sits in a family, and depends only on what .bloup/families.ts allows that family;
// its tests may also use the dev-only families.
export const crateDependencies: ScopeCheck = ({ root, paths }) => {
  const problems: string[] = []
  const crates = new Map<string, Crate>()
  for (const entry of paths) {
    if (entry.type !== "file" || !crateManifest.test(entry.path)) continue
    const dir = path.dirname(entry.path)
    const family = familyOf(dir)
    const manifest = readManifest(readFileSync(path.join(root, entry.path), "utf8"))
    if (family === undefined) problems.push(`${dir}: not in a known family (see .bloup/families.ts)`)
    else if (manifest.name === undefined) problems.push(`${entry.path}: no [package] name`)
    else crates.set(manifest.name, { dir, family, manifest })
  }
  for (const crate of crates.values()) {
    for (const dependency of crate.manifest.dependencies) {
      const problem = dependencyProblem(crate, dependency, crates)
      if (problem !== undefined) problems.push(problem)
    }
    for (const dependency of crate.manifest.devDependencies) {
      const problem = devDependencyProblem(crate, dependency, crates)
      if (problem !== undefined) problems.push(problem)
    }
  }
  return problems.length === 0 ? [true] : [false, problems]
}
