import type { Trait } from "@bloupdev/core"
import type { Applicability } from "./applicability.ts"
import { atomName, baseName, lengthProblems, withoutComments } from "./rustText.ts"

const inDomain = /\/src\/domains\/.+\/[^/]+$/
const functionBody = /\bfn\b[^;{]*\{/

function codeProblems(path: string, code: string): string[] {
  const problems: string[] = []
  if (/\bimpl\b/.test(code)) problems.push(`${path}: has an impl block; logic belongs in a folder atom`)
  if (functionBody.test(code)) problems.push(`${path}: has a function body; logic belongs in a folder atom`)
  return problems
}

// A file atom holds declarations only: types, port signatures, constants.
export function fileAtom<N extends string>(
  name: N,
  suffix: string,
  extraProblems?: (path: string, code: string) => string[],
): Trait<{ stem: string }, Applicability, "file"> & { name: N } {
  return {
    name,
    target: "file",
    check({ path, content: [file] }) {
      const fileName = baseName(path.path)
      if (!fileName.endsWith(suffix)) return [false, { applicable: false }, [`${path.path}: not a ${suffix} file`]]
      const stem = fileName.slice(0, -".rs".length)
      const code = withoutComments(file.text)
      const problems = [
        ...(atomName.test(stem) ? [] : [`${path.path}: atom names are snake_case`]),
        ...(inDomain.test(path.path) ? [] : [`${path.path}: atoms live under src/domains/<domain>/`]),
        ...codeProblems(path.path, code),
        ...(extraProblems?.(path.path, code) ?? []),
        ...lengthProblems(path.path, file.text),
      ]
      return problems.length === 0 ? [true, { stem }] : [false, { applicable: true }, problems]
    },
  }
}
