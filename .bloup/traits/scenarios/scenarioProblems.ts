import type { ContentEntry } from "@bloupdev/core"
import { baseName } from "../rustText.ts"
import { readScenarios } from "./readScenarios.ts"
import { testNames } from "./testNames.ts"

const intTestWiring = /#\[cfg\(test\)\]\s*mod int_test;/

function textOf(content: readonly ContentEntry[], name: string): string | undefined {
  const entry = content.find((candidate) => baseName(candidate.path.path) === name)
  return entry !== undefined && "text" in entry ? entry.text : undefined
}

function matchProblems(path: string, ids: readonly string[], tests: readonly string[]): string[] {
  return [
    ...ids.filter((id) => !tests.includes(id)).map((id) => `${path}/int_test.rs: scenario ${id} has no #[test] fn ${id}`),
    ...tests.filter((test) => !ids.includes(test)).map((test) => `${path}/int_test.rs: test ${test} has no scenario`),
  ]
}

// A domain with a logic atom has scenarios.yml and int_test.rs, with exactly one test per scenario.
// A domain without logic may have both, never only one.
export function scenarioProblems(path: string, content: readonly ContentEntry[], hasLogic: boolean): string[] {
  const scenarios = textOf(content, "scenarios.yml")
  const intTest = textOf(content, "int_test.rs")
  if (!hasLogic && scenarios === undefined && intTest === undefined) return []
  const problems: string[] = []
  if (scenarios === undefined) problems.push(`${path}: missing scenarios.yml`)
  if (intTest === undefined) problems.push(`${path}: missing int_test.rs`)
  if (scenarios === undefined || intTest === undefined) return problems
  if (!intTestWiring.test(textOf(content, "mod.rs") ?? "")) problems.push(`${path}/mod.rs: does not declare #[cfg(test)] mod int_test;`)
  const read = readScenarios(scenarios)
  problems.push(...read.problems.map((problem) => `${path}/scenarios.yml: ${problem}`))
  return [...problems, ...matchProblems(path, read.scenarios.map((scenario) => scenario.id), testNames(intTest))]
}
