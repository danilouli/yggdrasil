export type Manifest = { name: string | undefined; dependencies: string[]; devDependencies: string[] }

const header = /^\s*\[([^\]]+)\]\s*$/
const key = /^\s*([A-Za-z0-9_-]+)\s*[.=]/
const quoted = /=\s*"([^"]+)"/
const tables = { dependencies: "dependencies", "dev-dependencies": "devDependencies" } as const

function tableOf(section: string): (typeof tables)[keyof typeof tables] | undefined {
  return tables[section as keyof typeof tables]
}

// Reads only what the dependency check needs from a Cargo.toml: the package name,
// [dependencies] and [dev-dependencies].
export function readManifest(text: string): Manifest {
  const manifest: Manifest = { name: undefined, dependencies: [], devDependencies: [] }
  let section = ""
  for (const line of text.split("\n")) {
    const table = header.exec(line)?.[1]?.trim()
    if (table !== undefined) {
      section = table
      const dot = table.indexOf(".")
      const inline = dot === -1 ? undefined : tableOf(table.slice(0, dot))
      if (inline !== undefined) manifest[inline].push(table.slice(dot + 1))
      continue
    }
    const name = key.exec(line)?.[1]
    if (name === undefined) continue
    if (section === "package" && name === "name") manifest.name = quoted.exec(line)?.[1]
    const list = tableOf(section)
    if (list !== undefined) manifest[list].push(name)
  }
  return manifest
}
