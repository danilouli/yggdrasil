import { familyOf } from "../families.ts"
import { fileAtom } from "./fileAtom.ts"

function typeProblems(path: string, code: string): string[] {
  const crateDir = path.split("/src/")[0] ?? ""
  if (familyOf(crateDir) === "core/domain" && /\btrait\b/.test(code)) {
    return [`${path}: domain traits are ports and belong in *_port.rs`]
  }
  return []
}

// `*_type.rs`: structs and enums (no function bodies, no impls; domain ports live in `*_port.rs`).
export default fileAtom("rs-types" as const, "_type.rs", typeProblems)
