import { familyOf } from "../families.ts"
import { fileAtom } from "./fileAtom.ts"

const traitDecl = /\btrait\b/g
const pubTrait = /\bpub\s+trait\b/g
const dataType = /\b(?:struct|enum)\b/

function portProblems(path: string, code: string): string[] {
  const problems: string[] = []
  const crateDir = path.split("/src/")[0] ?? ""
  if (familyOf(crateDir) !== "core/domain") {
    problems.push(`${path}: ports live in core/domain`)
  }
  const traits = [...code.matchAll(traitDecl)]
  const pubTraits = [...code.matchAll(pubTrait)]
  if (traits.length !== 1 || pubTraits.length !== 1) {
    problems.push(`${path}: a port atom declares exactly one pub trait`)
  }
  if (dataType.test(code)) {
    problems.push(`${path}: structs and enums belong in *_type.rs`)
  }
  return problems
}

// `*_port.rs`: a single domain port (pub trait with signatures only), in core/domain.
export default fileAtom("rs-port" as const, "_port.rs", portProblems)
