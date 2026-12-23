import { existsSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { featureBacklog } from 'lumpcode'

const lumpDir = path.dirname(fileURLToPath(import.meta.url))
const repoRoot = path.resolve(lumpDir, '../../..')
const promptsDir = path.join(lumpDir, 'prompts')

type StageContext = {
  variables: Record<string, unknown>
}

function readTemplate(stage: 'testImpl' | 'impl' | 'directImpl'): string {
  return readFileSync(path.join(promptsDir, `${stage}.md`), 'utf8').trim()
}

function existingAtLinks(relativePaths: readonly string[]): string {
  return relativePaths
    .filter((relPath) => existsSync(path.join(repoRoot, relPath)))
    .map((relPath) => `- @${relPath}`)
    .join('\n')
}

function umbrellaDirOf(itemDir: string): string | undefined {
  const parts = itemDir.split('/')
  if (parts.length >= 3 && parts[parts.length - 2] === 'tickets') {
    return parts.slice(0, -2).join('/')
  }
  return undefined
}

function contextFilesFor(itemDir: string): string {
  const umbrellaDir = umbrellaDirOf(itemDir)
  const candidates: string[] = []
  if (umbrellaDir !== undefined) {
    candidates.push(
      `${umbrellaDir}/requirements.md`,
      `${umbrellaDir}/types.md`,
      `${umbrellaDir}/memo.md`,
    )
  }
  candidates.push(
    `${itemDir}/desc.yml`,
    `${itemDir}/requirements.md`,
    `${itemDir}/types.md`,
    `${itemDir}/expect.yml`,
    `${itemDir}/memo.md`,
    `${itemDir}/testPlan.md`,
  )
  return existingAtLinks(candidates)
}

function renderStagePrompt(
  stage: 'testImpl' | 'impl' | 'directImpl',
  context: StageContext,
): string {
  const taskName = String(context.variables.TASK_NAME ?? '')
  const task = String(context.variables.TASK ?? '')
  const itemDir = String(context.variables.BACKLOG_ITEM_DIR ?? '')
  const stagesRaw = String(context.variables.STAGES ?? context.variables.WORKFLOW ?? '')
  const hadTestImpl = stagesRaw.split(',').includes('testImpl')
  const testImplNote = hadTestImpl
    ? 'Tests were written in `testImpl` with `#[ignore]` over `todo!()` stubs. Remove `#[ignore]` and `todo!()` and make all tests pass; only edit tests if genuinely necessary.'
    : 'Add or update unit tests, integration scenarios, properties, and proofs as required by `requirements.md`.'

  return readTemplate(stage)
    .replaceAll('{{TASK_NAME}}', taskName)
    .replaceAll('{{TASK}}', task)
    .replaceAll('{{CONTEXT_FILES}}', contextFilesFor(itemDir))
    .replaceAll('{{TEST_IMPL_NOTE}}', testImplNote)
}

export default featureBacklog({
  configUrl: import.meta.url,
  agent: {
    command: 'claude-code',
    model: 'opus',
  },
  primaryDiscoveryBranch: 'main',
  implValidateCommand: ({ context }) =>
    context.variables.BACKLOG_STAGE === 'testImpl'
      ? 'npm run check:rust && npm run check:arch && npm run typecheck'
      : 'npm run check',
  prompts: {
    testImpl: ({ context }) => renderStagePrompt('testImpl', context),
    impl: ({ context }) => renderStagePrompt('impl', context),
    directImpl: ({ context }) => renderStagePrompt('directImpl', context),
  },
})
