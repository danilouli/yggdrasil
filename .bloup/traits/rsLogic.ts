import type { ContentEntry, Trait } from "@bloupdev/core"
import type { Applicability } from "./applicability.ts"
import { propertyFiles, propertyProblems } from "./properties/propertyProblems.ts"
import { atomName, baseName, lengthProblems } from "./rustText.ts"

const inDomain = /\/src\/domains\/.+\/[^/]+$/
const required = ["mod.rs", "entry.rs", "unit_test.rs"]
const allowed = new Set([...required, ...propertyFiles])
const wiring: Record<string, RegExp> = {
  "entry.rs": /^mod entry;$/m,
  "unit_test.rs": /#\[cfg\(test\)\]\s*mod unit_test;/,
}

function shapeProblems(path: string, names: readonly string[], content: readonly ContentEntry[]): string[] {
  const problems: string[] = []
  if (!atomName.test(baseName(path))) problems.push(`${path}: atom names are snake_case`)
  if (!inDomain.test(path)) problems.push(`${path}: atoms live under src/domains/<domain>/`)
  for (const name of required) if (!names.includes(name)) problems.push(`${path}: missing ${name}`)
  for (const entry of content) {
    const name = baseName(entry.path.path)
    if (entry.path.type === "folder" || !allowed.has(name)) problems.push(`${path}: unexpected ${name}`)
  }
  return problems
}

function fileProblems(path: string, content: readonly ContentEntry[]): string[] {
  const modRs = content.find((entry) => baseName(entry.path.path) === "mod.rs")
  const barrel = modRs !== undefined && "text" in modRs ? modRs.text : ""
  const problems = propertyProblems(path, content)
  for (const entry of content) {
    if (!("text" in entry)) continue
    const name = baseName(entry.path.path)
    const declared = wiring[name]
    if (declared !== undefined && !declared.test(barrel)) problems.push(`${path}/mod.rs: does not declare ${name} as ${declared.source}`)
    problems.push(...lengthProblems(entry.path.path, entry.text))
  }
  return problems
}

// A folder atom with logic: mod.rs (barrel), entry.rs, unit_test.rs, and optional properties:
// properties.yml with the property_test.rs (proptest) and proof.rs (Kani) it lists.
export default {
  name: "rs-logic" as const,
  target: "folder" as const,
  check({ path, content }) {
    const names = content.map((entry) => baseName(entry.path.path))
    if (!names.includes("entry.rs")) return [false, { applicable: false }, [`${path.path}: no entry.rs`]]
    const shape = shapeProblems(path.path, names, content)
    if (shape.length > 0) return [false, { applicable: true }, shape]
    const files = fileProblems(path.path, content)
    return files.length === 0 ? [true, { proof: names.includes("proof.rs") }] : [false, { applicable: true }, files]
  },
} satisfies Trait<{ proof: boolean }, Applicability, "folder">
