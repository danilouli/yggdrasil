import { testNames } from "../scenarios/testNames.ts"
import { proofHarnesses } from "./proofHarnesses.ts"

// The files a property can be checked by: each one's mod.rs wiring and the harnesses it holds.
export type Checker = { wiring: RegExp; harness: string; harnesses: (text: string) => string[] }

export const checkers: Record<string, Checker> = {
  "property_test.rs": { wiring: /#\[cfg\(test\)\]\s*mod property_test;/, harness: "#[test] fn", harnesses: testNames },
  "proof.rs": {
    wiring: /#\[cfg\(kani\)\]\s*mod proof;/,
    harness: "#[kani::proof] fn",
    harnesses: (text) => proofHarnesses(text).map(({ name }) => name),
  },
}
