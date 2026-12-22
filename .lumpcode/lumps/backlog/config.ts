import { featureBacklog } from 'lumpcode'

export default featureBacklog({
  configUrl: import.meta.url,
  agent: { command: 'claude-code' },
  primaryDiscoveryBranch: 'main',
  implValidateCommand: 'npm run check',
})
