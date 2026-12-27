import type { SystemState } from '@services/api/types/SystemState';

export function commandsFor(s: SystemState, apiUrl: string) {
  const node = s.tools.find((x) => x.name === 'node')?.path ?? 'node';
  const script = `${s.engine_folder.replaceAll('\\', '/')}/apps/mcp-server/src/index.ts`;
  const args = ['--experimental-strip-types', '--no-warnings', script];
  return {
    claude: `claude mcp add motion-studio --scope user --env MOTION_STUDIO_API_URL=${apiUrl} -- "${node}" ${args.slice(0, 2).join(' ')} "${script}"`,
    json: JSON.stringify({ mcpServers: { 'motion-studio': { command: node, args, env: { MOTION_STUDIO_API_URL: apiUrl } } } }, null, 2),
  };
}
