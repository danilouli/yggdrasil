import { fileAtom } from "./fileAtom.ts"

// `*_type.rs`: structs, enums, and ports (traits with signatures only).
export default fileAtom("rs-types" as const, "_type.rs")
