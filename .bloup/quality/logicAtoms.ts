import { readTraitMemory } from "@bloupdev/core"

// The folders where the rs-logic trait holds, from the cache `bloup check traits` writes.
export function logicAtoms(root: string): string[] {
  const atoms: string[] = []
  for (const [path, traits] of readTraitMemory(root)) {
    if (traits.get("rs-logic")?.[0] === true) atoms.push(path)
  }
  return atoms.sort()
}
