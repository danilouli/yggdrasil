import { parse } from "yaml"

// Parses a YAML file, or says in one line why it is not YAML.
export function parsed(text: string): { value: unknown } | { problem: string } {
  try {
    return { value: parse(text) as unknown }
  } catch (error) {
    return { problem: `invalid YAML: ${error instanceof Error ? error.message.split("\n")[0] : String(error)}` }
  }
}

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
}
