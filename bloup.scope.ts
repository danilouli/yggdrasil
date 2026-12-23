import type { Scope } from "@bloupdev/core"
import { allChecks } from "./.bloup/scopes/allChecks.ts"
import { crateDependencies } from "./.bloup/scopes/crateDependencies.ts"
import { rustSources } from "./.bloup/scopes/rustSources.ts"
import type { TraitName } from "./.bloup/traits/index.ts"

export default {
  root: true,
  traits: ["rs-domain", "rs-logic", "rs-types", "rs-port", "rs-const"] satisfies TraitName[],
  autoIgnoreDirectFolderAtomFiles: true,
  check: allChecks([rustSources, crateDependencies]),
} satisfies Scope
