import { limits } from "../../limits.ts"
import { withoutComments } from "../rustText.ts"

// A run of attributes, then the function they sit on.
const attributedFunction = /((?:#\[[^\]]*\]\s*)+)(?:pub\s+)?fn\s+([A-Za-z0-9_]+)/g
const unwind = /#\[kani::unwind\((\d+)\)\]/
const anyVec = /any_vec::<([^>]*)>/g

// The `#[kani::proof]` functions of a proof.rs, with their unwind bound when they declare one.
export function proofHarnesses(text: string): { name: string; unwind: number | undefined }[] {
  return [...withoutComments(text).matchAll(attributedFunction)]
    .filter(([, attributes = ""]) => attributes.includes("#[kani::proof]"))
    .map(([, attributes = "", name = ""]) => ({ name, unwind: Number(unwind.exec(attributes)?.[1]) || undefined }))
}

// Every proof bounds its loops, and its symbolic vectors, within .bloup/limits.ts.
export function proofShapeProblems(file: string, text: string): string[] {
  const problems: string[] = []
  for (const { name, unwind } of proofHarnesses(text)) {
    if (unwind === undefined) problems.push(`${file}: proof ${name} has no #[kani::unwind(n)]`)
    else if (unwind > limits.maxUnwind) problems.push(`${file}: proof ${name} unwinds ${unwind}, the limit is ${limits.maxUnwind}`)
  }
  for (const [, generics = ""] of withoutComments(text).matchAll(anyVec)) {
    const length = Number(generics.slice(generics.lastIndexOf(",") + 1).trim())
    if (!Number.isInteger(length)) problems.push(`${file}: any_vec::<${generics}> needs a literal length`)
    else if (length > limits.maxSymbolicLen) problems.push(`${file}: any_vec of length ${length}, the limit is ${limits.maxSymbolicLen}`)
  }
  return problems
}
