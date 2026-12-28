import type { SystemState } from '@services/api/types/SystemState';

export type Kind = 'terminal' | 'editeur' | 'bureau' | 'autre';
export interface Client {
  id: string;
  name: string;
  kind: Kind;
  /** How it names itself when it connects. */
  said?: RegExp;
  /** A command to paste, or a file to complete, or a menu that opens that file. */
  way: 'command' | 'file' | 'click';
  /** The file or the menu. */
  where?: string;
  text: string;
}

/** Pasting again must work: the former server of the same name goes first, and its absence is not a failure. */
const again = (remove: string, add: string) => `${remove}; ${add}`;

const NAME = 'motion-studio';

/** Each program has its own way to declare the same server. Checked in their documentation in December 2026. */
export function clientsFor(s: SystemState, apiUrl: string): Client[] {
  const windows = /^[a-z]:|\\/i.test(s.engine_folder);
  const node = s.tools.find((x) => x.name === 'node')?.path ?? 'node';
  const script = `${s.engine_folder.replaceAll('\\', '/')}/apps/mcp-server/src/index.ts`;
  const args = ['--experimental-strip-types', '--no-warnings', script];
  const env = { MOTION_STUDIO_API_URL: apiUrl };
  const started = `"${node}" ${args[0]} ${args[1]} "${script}"`;
  const variable = `MOTION_STUDIO_API_URL=${apiUrl}`;
  const json = (x: unknown) => JSON.stringify(x, null, 2);
  const usual = json({ mcpServers: { [NAME]: { command: node, args, env } } });
  const home = (path: string) => (windows ? `%USERPROFILE%\\${path.replaceAll('/', '\\')}` : `~/${path}`);
  return [
    { id: 'claude-code', name: 'Claude Code', kind: 'terminal', said: /claude-code/i, way: 'command', text: again(`claude mcp remove ${NAME} --scope user`, `claude mcp add ${NAME} --scope user --env ${variable} -- ${started}`) },
    { id: 'codex', name: 'Codex (OpenAI)', kind: 'terminal', said: /codex/i, way: 'command', text: again(`codex mcp remove ${NAME}`, `codex mcp add ${NAME} --env ${variable} -- ${started}`) },
    { id: 'gemini', name: 'Gemini CLI', kind: 'terminal', said: /gemini/i, way: 'file', where: home('.gemini/settings.json'), text: usual },
    { id: 'opencode', name: 'OpenCode', kind: 'terminal', said: /opencode/i, way: 'file', where: home('.config/opencode/opencode.json'), text: json({ $schema: 'https://opencode.ai/config.json', mcp: { [NAME]: { type: 'local', command: [node, ...args], environment: env } } }) },
    { id: 'cursor', name: 'Cursor', kind: 'editeur', said: /cursor/i, way: 'file', where: home('.cursor/mcp.json'), text: usual },
    { id: 'vscode', name: 'VS Code (Copilot)', kind: 'editeur', said: /visual studio code|vscode/i, way: 'click', where: 'Ctrl+Maj+P / Ctrl+Shift+P › MCP: Open User Configuration', text: json({ servers: { [NAME]: { type: 'stdio', command: node, args, env } } }) },
    { id: 'windsurf', name: 'Windsurf', kind: 'editeur', said: /windsurf|codeium/i, way: 'file', where: home('.codeium/windsurf/mcp_config.json'), text: usual },
    { id: 'zed', name: 'Zed', kind: 'editeur', said: /^zed/i, way: 'click', where: 'zed: open settings', text: json({ context_servers: { [NAME]: { command: node, args, env } } }) },
    { id: 'cline', name: 'Cline', kind: 'editeur', said: /cline/i, way: 'click', where: 'Cline › MCP Servers › Configure MCP Servers', text: usual },
    { id: 'jetbrains', name: 'JetBrains', kind: 'editeur', said: /jetbrains|intellij|junie/i, way: 'click', where: 'Settings › Tools › AI Assistant › Model Context Protocol (MCP) › Add', text: usual },
    { id: 'claude-desktop', name: 'Claude Desktop', kind: 'bureau', said: /claude-ai|claude desktop/i, way: 'file', where: windows ? '%APPDATA%\\Claude\\claude_desktop_config.json' : '~/Library/Application Support/Claude/claude_desktop_config.json', text: usual },
    { id: 'lmstudio', name: 'LM Studio', kind: 'bureau', said: /lm.?studio/i, way: 'click', where: 'Program › Install › Edit mcp.json', text: usual },
    { id: 'autre', name: 'MCP', kind: 'autre', way: 'file', where: 'mcp.json', text: usual },
  ];
}
