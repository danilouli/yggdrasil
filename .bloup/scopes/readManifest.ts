export type Manifest = { name: string | undefined; dependencies: string[] }

const header = /^\s*\[([^\]]+)\]\s*$/
const key = /^\s*([A-Za-z0-9_-]+)\s*[.=]/
const quoted = /=\s*"([^"]+)"/

// Reads only what the dependency check needs from a Cargo.toml: the package name and [dependencies].
export function readManifest(text: string): Manifest {
  const manifest: Manifest = { name: undefined, dependencies: [] }
  let section = ""
  for (const line of text.split("\n")) {
    const table = header.exec(line)?.[1]?.trim()
    if (table !== undefined) {
      section = table
      if (table.startsWith("dependencies.")) manifest.dependencies.push(table.slice("dependencies.".length))
      continue
    }
    const name = key.exec(line)?.[1]
    if (name === undefined) continue
    if (section === "package" && name === "name") manifest.name = quoted.exec(line)?.[1]
    if (section === "dependencies") manifest.dependencies.push(name)
  }
  return manifest
}
