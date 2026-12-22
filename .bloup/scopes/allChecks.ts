import type { ScopeCheck } from "@bloupdev/core"

// Runs every check and reports all their problems together.
export function allChecks(checks: readonly ScopeCheck[]): ScopeCheck {
  return async (input) => {
    const problems: string[] = []
    for (const check of checks) {
      const result = await check(input)
      if (!result[0]) problems.push(...result[1])
    }
    return problems.length === 0 ? [true] : [false, problems]
  }
}
