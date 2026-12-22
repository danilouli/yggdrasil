import type { Json } from "@bloupdev/core"

// Data of a trait that does not hold: was the path even trying to be this shape?
// Reports only explain the shapes that applied.
export type Applicability = { applicable: boolean }

export function applied(data: Json): boolean {
  return typeof data === "object" && data !== null && !Array.isArray(data) && data.applicable === true
}
