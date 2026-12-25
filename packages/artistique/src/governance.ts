import crypto from 'node:crypto';

export type AgentRole = 'viewer' | 'editor' | 'reviewer' | 'renderer' | 'admin';

export type GovernanceAction =
  | 'read'
  | 'patch'
  | 'validate'
  | 'render'
  | 'delete_project'
  | 'manage_permissions';

export const ROLE_PERMISSIONS: Record<AgentRole, ReadonlySet<GovernanceAction>> = {
  viewer: new Set(['read']),
  reviewer: new Set(['read', 'validate']),
  editor: new Set(['read', 'validate', 'patch']),
  renderer: new Set(['read', 'validate', 'render']),
  admin: new Set(['read', 'validate', 'patch', 'render', 'delete_project', 'manage_permissions']),
};

export function hasRolePermission(role: AgentRole, action: GovernanceAction): boolean {
  return ROLE_PERMISSIONS[role]?.has(action) ?? false;
}

export function assertRolePermission(role: AgentRole, action: GovernanceAction): void {
  if (!hasRolePermission(role, action)) {
    throw new Error(`PERMISSION_DENIED: role "${role}" is not allowed to perform "${action}".`);
  }
}

export interface AuditLogEntry {
  operationId: string;
  agentId: string;
  role: AgentRole;
  projectId: string;
  sceneId?: string;
  action: string;
  timestamp: string;
  revisionBefore?: number;
  revisionAfter?: number;
}

export function createAuditEntry(input: Omit<AuditLogEntry, 'operationId' | 'timestamp'>): AuditLogEntry {
  return {
    operationId: `op-${crypto.randomBytes(6).toString('hex')}`,
    timestamp: new Date().toISOString(),
    ...input,
  };
}
