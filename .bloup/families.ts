// The one source of truth for which crate family may depend on which.
// A crate lives at crates/core/<part> or crates/<family>/<name>.
// Checked by .bloup/scopes/crateDependencies.ts.

export type Family =
  | "core/extensions"
  | "core/domain"
  | "core/utils"
  | "core/usages"
  | "libs"
  | "drivers"
  | "injectables"
  | "operators"
  | "apps"
  | "tools"

// `external`: the crates.io dependencies allowed in [dependencies]; "any" lets the family pick.
type Rule = { internal: readonly Family[]; external: readonly string[] | "any" }

const core = ["core/extensions", "core/domain", "core/utils"] as const

export const families: Record<Family, Rule> = {
  "core/extensions": { internal: [], external: [] },
  "core/domain": { internal: ["core/extensions"], external: [] },
  "core/utils": { internal: ["core/domain", "core/extensions"], external: [] },
  "core/usages": { internal: [...core], external: [] },
  libs: { internal: [...core, "libs"], external: "any" },
  drivers: { internal: ["core/extensions", "drivers"], external: "any" },
  injectables: { internal: [...core, "drivers"], external: [] },
  operators: { internal: [...core, "core/usages", "injectables", "drivers"], external: [] },
  apps: { internal: [...core, "operators", "libs"], external: "any" },
  tools: { internal: [...core, "libs", "tools"], external: "any" },
}

// [dev-dependencies]: a crate's tests may also use these families (shared test helpers such as
// ygg-testkit), and any external crate. No family lists them in `internal`, so they never reach
// production code.
export const devOnly: readonly Family[] = ["tools"]

export function familyOf(crateDir: string): Family | undefined {
  const [top, group, name, ...rest] = crateDir.split("/")
  if (top !== "crates" || name === undefined || rest.length > 0) return undefined
  const family = group === "core" ? `core/${name}` : group
  return family !== undefined && family in families ? (family as Family) : undefined
}
