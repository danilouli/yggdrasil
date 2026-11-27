import { withoutComments } from "../rustText.ts"

// `#[test]`, then any other attributes (`#[should_panic]`, ...), then the function.
const testFunction = /#\[test\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?fn\s+([A-Za-z0-9_]+)/g

// The names of the `#[test]` functions in a Rust file.
export function testNames(text: string): string[] {
  return [...withoutComments(text).matchAll(testFunction)].map((match) => match[1] ?? "")
}
