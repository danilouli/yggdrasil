import { isRecord, parsed } from "../yamlText.ts"
import { checkers } from "./checkers.ts"

// One property of an atom or a domain. `id` names its harness in every file of `checkedBy`,
// which maps each such file to the scope it checks the property over.
export type Property = { id: string; inputs: string; checkedBy: Record<string, string> }

const propertyId = /^[a-z][a-z0-9_]*$/
const fields = ["id", "why", "holds", "inputs"] as const

function readCheckedBy(value: unknown, at: string, problems: string[]): Record<string, string> {
  if (!isRecord(value) || Object.keys(value).length === 0) {
    problems.push(`${at}.checked_by must map ${Object.keys(checkers).join(" or ")} to a scope`)
    return {}
  }
  for (const [file, scope] of Object.entries(value)) {
    if (checkers[file] === undefined) problems.push(`${at}.checked_by: ${file} is not ${Object.keys(checkers).join(" or ")}`)
    if (typeof scope !== "string" || scope === "") problems.push(`${at}.checked_by.${file} must be a non-empty scope`)
  }
  return value as Record<string, string>
}

function readEntry(item: unknown, at: string, problems: string[]): Property | undefined {
  if (!isRecord(item)) {
    problems.push(`${at} must be an object with ${fields.join(", ")}, checked_by`)
    return undefined
  }
  const missing = fields.filter((field) => typeof item[field] !== "string" || item[field] === "")
  for (const field of missing) problems.push(`${at}.${field} must be a non-empty string`)
  const checkedBy = readCheckedBy(item.checked_by, at, problems)
  if (missing.length > 0) return undefined
  const property = { id: item.id, inputs: item.inputs, checkedBy } as Property
  if (!propertyId.test(property.id)) problems.push(`${at}.id "${property.id}" must match ${propertyId.source}`)
  return property
}

// Reads `properties: [{ id, why, holds, inputs, checked_by }, ...]`, and lists every problem.
export function readProperties(text: string): { properties: Property[]; problems: string[] } {
  const document = parsed(text)
  if ("problem" in document) return { properties: [], problems: [document.problem] }
  if (!isRecord(document.value) || !Array.isArray(document.value.properties)) {
    return { properties: [], problems: ["the root must be an object with a properties list"] }
  }
  const problems: string[] = []
  const properties: Property[] = []
  document.value.properties.forEach((item, index) => {
    const property = readEntry(item, `properties[${index}]`, problems)
    if (property === undefined) return
    if (properties.some(({ id }) => id === property.id)) problems.push(`property id "${property.id}" is duplicated`)
    properties.push(property)
  })
  if (properties.length === 0 && problems.length === 0) problems.push("lists no property")
  return { properties, problems }
}
