import { spawnSync } from "node:child_process"
import { closeSync, mkdirSync, openSync, readFileSync, writeFileSync } from "node:fs"
import path from "node:path"
import { limits } from "../limits.ts"
import { readKaniLog } from "./readKaniLog.ts"

// `npm run verify`: every Kani proof of the workspace, each stopped after proofTimeoutSeconds.
// Kani's full output goes to verify.log; each proof's verdict and time to proofs.json.
const root = process.cwd()
const cache = path.join(root, ".bloup/.cache")
const logFile = path.join(cache, "verify.log")
mkdirSync(cache, { recursive: true })
const timeout = `${limits.proofTimeoutSeconds}s`
const args = ["kani", "--workspace", "-Z", "unstable-options", "--harness-timeout", timeout]
const log = openSync(logFile, "w")
const run = spawnSync("cargo", args, { cwd: root, stdio: ["ignore", log, log] })
closeSync(log)
const proofs = readKaniLog(readFileSync(logFile, "utf8"))
const report = { generatedAt: new Date().toISOString(), timeoutSeconds: limits.proofTimeoutSeconds, proofs }
writeFileSync(path.join(cache, "proofs.json"), `${JSON.stringify(report, undefined, 2)}\n`)
for (const { harness, verdict, seconds } of proofs) {
  console.log(`${verdict.padEnd(9)} ${seconds === undefined ? "" : `${seconds.toFixed(1)}s `}${harness}`)
}
console.log(`\nper-proof report: .bloup/.cache/proofs.json, full output: .bloup/.cache/verify.log`)
const failed = run.status !== 0 || proofs.some(({ verdict }) => verdict !== "proven")
if (failed) console.log(proofs.length === 0 ? "VERIFY FAILED: cargo kani did not run, see verify.log" : "VERIFY FAILED")
process.exitCode = failed ? 1 : 0
