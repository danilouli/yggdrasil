import type { CheckTrait, ContentEntry, Trait } from "@bloupdev/core"
import type { Applicability } from "./applicability.ts"
import { propertyFiles, propertyProblems } from "./properties/propertyProblems.ts"
import { baseName, lengthProblems } from "./rustText.ts"
import { scenarioProblems } from "./scenarios/scenarioProblems.ts"

const domainPath = /\/src\/domains\/(?:[a-z][a-z0-9_]*\/domains\/)*[a-z][a-z0-9_]*$/
const ownFiles = new Set(["mod.rs", "int_test.rs", "scenarios.yml", ...propertyFiles])
const fileShapes = ["rs-types", "rs-port", "rs-const"]
const folderShapes = ["rs-logic", "rs-domain"]

function moduleName(name: string): string {
  return name.endsWith(".rs") ? name.slice(0, -".rs".length) : name
}

async function shapeOf(checkTrait: CheckTrait, entry: ContentEntry): Promise<string | undefined> {
  const shapes = entry.path.type === "file" ? fileShapes : folderShapes
  for (const shape of shapes) if ((await checkTrait(shape, entry.path.path))?.[0] === true) return shape
  return undefined
}

async function childProblems(path: string, content: readonly ContentEntry[], checkTrait: CheckTrait): Promise<string[]> {
  let hasLogic = false
  const modRs = content.find((entry) => baseName(entry.path.path) === "mod.rs")
  const barrel = modRs !== undefined && "text" in modRs ? modRs.text : ""
  const problems = lengthProblems(`${path}/mod.rs`, barrel)
  for (const entry of content) {
    const name = baseName(entry.path.path)
    if (ownFiles.has(name) || name === "domains") continue
    const shape = await shapeOf(checkTrait, entry)
    hasLogic ||= shape === "rs-logic"
    if (shape === undefined) problems.push(`${path}: ${name} is not an atom`)
    else if (!new RegExp(`^(?:pub )?mod ${moduleName(name)};$`, "m").test(barrel)) problems.push(`${path}/mod.rs: does not declare mod ${moduleName(name)};`)
  }
  return [...problems, ...scenarioProblems(path, content, hasLogic), ...propertyProblems(path, content)]
}

// A domain: src/domains/<name>/ with mod.rs, atoms, optional subdomains in domains/,
// scenarios.yml with its int_test.rs (required once the domain holds logic), and optional
// properties of several of its atoms together: properties.yml, property_test.rs, proof.rs.
export default {
  name: "rs-domain" as const,
  target: "folder" as const,
  async check({ path, content, checkTrait }) {
    if (!domainPath.test(path.path)) return [false, { applicable: false }, [`${path.path}: a domain sits at src/domains/<name>`]]
    if (!content.some((entry) => baseName(entry.path.path) === "mod.rs")) return [false, { applicable: true }, [`${path.path}: missing mod.rs`]]
    const problems = await childProblems(path.path, content, checkTrait)
    return problems.length === 0 ? [true, null] : [false, { applicable: true }, problems]
  },
} satisfies Trait<null, Applicability, "folder">
