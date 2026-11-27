import { limits } from "../limits.ts"

export const atomName = /^[a-z][a-z0-9_]*$/

export function baseName(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1)
}

export function withoutComments(text: string): string {
  return text.replace(/\/\/.*$/gm, "")
}

export function lengthProblems(path: string, text: string): string[] {
  const lines = text.split("\n").length
  return lines > limits.maxLines ? [`${path}: ${lines} lines, the limit is ${limits.maxLines}`] : []
}
