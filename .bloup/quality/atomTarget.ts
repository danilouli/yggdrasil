import { readFileSync } from "node:fs"
import path from "node:path"
import { readManifest } from "../scopes/readManifest.ts"

// What cargo needs to run one atom's unit tests alone.
export type AtomTarget = { atom: string; entry: string; crate: string; filter: string }

const atomPath = /^(crates\/.+?)\/src\/(domains\/.+)$/

export function atomTarget(root: string, atom: string): AtomTarget | undefined {
  const match = atomPath.exec(atom)
  if (match === null) return undefined
  const [, crateDir = "", modulePath = ""] = match
  const crate = readManifest(readFileSync(path.join(root, crateDir, "Cargo.toml"), "utf8")).name
  if (crate === undefined) return undefined
  // A test's full name is its module path: domains::graph::add_session::unit_test::<fn>.
  const filter = `${modulePath.split("/").join("::")}::unit_test::`
  return { atom, entry: `${atom}/entry.rs`, crate, filter }
}
