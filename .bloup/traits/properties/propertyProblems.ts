import type { ContentEntry } from "@bloupdev/core"
import { baseName } from "../rustText.ts"
import { checkers, type Checker } from "./checkers.ts"
import { proofShapeProblems } from "./proofHarnesses.ts"
import { readProperties, type Property } from "./readProperties.ts"

// The files of an atom or a domain that hold its properties.
export const propertyFiles = ["properties.yml", ...Object.keys(checkers)]

const testkitImport = /\buse\s+ygg_testkit::[^;]*;/g

// The inputs fn is defined in the file, or imported from ygg-testkit's shared generators.
function providesInputs(text: string, inputs: string): boolean {
  const name = new RegExp(`\\b${inputs}\\b(?!\\s+as\\b)`)
  if (new RegExp(`\\bfn\\s+${inputs}\\b`).test(text)) return true
  return [...text.matchAll(testkitImport)].some(([statement]) => name.test(statement))
}

function textOf(content: readonly ContentEntry[], name: string): string | undefined {
  const entry = content.find((candidate) => baseName(candidate.path.path) === name)
  return entry !== undefined && "text" in entry ? entry.text : undefined
}

// One checker file against the properties that list it: it exists exactly when used, is wired,
// and holds one harness per property, plus each property's inputs fn.
function checkerProblems(at: string, file: string, checker: Checker, text: string | undefined, listing: Property[], barrel: string): string[] {
  if (text === undefined) return listing.length > 0 ? [`${at}: missing ${file}, listed by ${listing.map(({ id }) => id).join(", ")}`] : []
  if (listing.length === 0) return [`${at}/${file}: no property in properties.yml lists it`]
  const problems = checker.wiring.test(barrel) ? [] : [`${at}/mod.rs: does not declare ${file} as ${checker.wiring.source}`]
  const ids = listing.map(({ id }) => id)
  const harnesses = checker.harnesses(text)
  problems.push(...ids.filter((id) => !harnesses.includes(id)).map((id) => `${at}/${file}: property ${id} has no ${checker.harness} ${id}`))
  problems.push(...harnesses.filter((name) => !ids.includes(name)).map((name) => `${at}/${file}: ${name} is not in properties.yml`))
  for (const { id, inputs } of listing) {
    if (!providesInputs(text, inputs)) problems.push(`${at}/${file}: property ${id} has no inputs fn ${inputs}, defined or imported from ygg_testkit`)
  }
  return problems
}

// An atom's or a domain's properties.yml, matched one to one with the harnesses of the files it lists.
// No properties.yml means no property file at all.
export function propertyProblems(at: string, content: readonly ContentEntry[]): string[] {
  const declared = textOf(content, "properties.yml")
  const present = Object.keys(checkers).filter((file) => textOf(content, file) !== undefined)
  if (declared === undefined) return present.map((file) => `${at}/${file}: its properties must be declared in properties.yml`)
  const read = readProperties(declared)
  const problems = read.problems.map((problem) => `${at}/properties.yml: ${problem}`)
  const barrel = textOf(content, "mod.rs") ?? ""
  for (const [file, checker] of Object.entries(checkers)) {
    const listing = read.properties.filter(({ checkedBy }) => file in checkedBy)
    problems.push(...checkerProblems(at, file, checker, textOf(content, file), listing, barrel))
  }
  const proof = textOf(content, "proof.rs")
  return proof === undefined ? problems : [...problems, ...proofShapeProblems(`${at}/proof.rs`, proof)]
}
