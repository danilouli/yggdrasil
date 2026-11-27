import { parse } from "yaml"

// One integration scenario of a domain. `id` is also the name of its `#[test] fn` in int_test.rs.
export type Scenario = { id: string; title: string; then: string }

const scenarioId = /^[a-z][a-z0-9_]*$/
const fields = ["id", "title", "then"] as const

function parsed(text: string): { value: unknown } | { problem: string } {
  try {
    return { value: parse(text) as unknown }
  } catch (error) {
    return { problem: `invalid YAML: ${error instanceof Error ? error.message.split("\n")[0] : String(error)}` }
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}

function readEntry(item: unknown, index: number, problems: string[]): Scenario | undefined {
  if (!isRecord(item)) {
    problems.push(`scenarios[${index}] must be an object with ${fields.join(", ")}`)
    return undefined
  }
  const missing = fields.filter((field) => typeof item[field] !== "string" || item[field] === "")
  for (const field of missing) problems.push(`scenarios[${index}].${field} must be a non-empty string`)
  if (missing.length > 0) return undefined
  const scenario = { id: item.id, title: item.title, then: item.then } as Scenario
  if (!scenarioId.test(scenario.id)) problems.push(`scenarios[${index}].id "${scenario.id}" must match ${scenarioId.source}`)
  return scenario
}

// Reads `scenarios: [{ id, title, then }, ...]`, and lists every problem with the file.
export function readScenarios(text: string): { scenarios: Scenario[]; problems: string[] } {
  const document = parsed(text)
  if ("problem" in document) return { scenarios: [], problems: [document.problem] }
  if (!isRecord(document.value) || !Array.isArray(document.value.scenarios)) {
    return { scenarios: [], problems: ["the root must be an object with a scenarios list"] }
  }
  const problems: string[] = []
  const scenarios: Scenario[] = []
  const seen = new Set<string>()
  document.value.scenarios.forEach((item, index) => {
    const scenario = readEntry(item, index, problems)
    if (scenario === undefined) return
    if (seen.has(scenario.id)) problems.push(`scenario id "${scenario.id}" is duplicated`)
    seen.add(scenario.id)
    scenarios.push(scenario)
  })
  if (scenarios.length === 0 && problems.length === 0) problems.push("lists no scenario")
  return { scenarios, problems }
}
