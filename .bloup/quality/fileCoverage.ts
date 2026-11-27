// The parts of an `llvm-cov export` JSON report this check reads.
type Summary = { covered: number; count: number }
// [line, column, count, hasCount, isRegionEntry, isGapRegion]
type Segment = [number, number, number, boolean, boolean, boolean]
type FileReport = { filename: string; summary: { lines: Summary; regions: Summary }; segments: Segment[] }
type Report = { data: { files: FileReport[] }[] }

export type FileCoverage = { lines: Summary; regions: Summary; uncoveredLines: number[] }

function percent(summary: Summary): number {
  return summary.count === 0 ? 100 : (summary.covered / summary.count) * 100
}

export function meets(coverage: FileCoverage, minimum: number): boolean {
  return percent(coverage.lines) >= minimum && percent(coverage.regions) >= minimum
}

// The coverage of one file, by its absolute path, or undefined when no test reached it at all.
export function fileCoverage(json: string, file: string): FileCoverage | undefined {
  const report = JSON.parse(json) as Report
  const found = report.data.flatMap((entry) => entry.files).find((entry) => entry.filename === file)
  if (found === undefined) return undefined
  const missed = found.segments.filter(([, , count, hasCount, isEntry, isGap]) => hasCount && isEntry && !isGap && count === 0)
  const uncoveredLines = [...new Set(missed.map(([line]) => line))].sort((a, b) => a - b)
  return { lines: found.summary.lines, regions: found.summary.regions, uncoveredLines }
}
