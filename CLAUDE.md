# Motion Studio (MDE)

This repository uses [`.agents/`](.agents/) as the **single source of truth** for AI agent instructions, rules, specialized agents, hooks, and skills.

- Project context & rules: [`.agents/CLAUDE.md`](.agents/CLAUDE.md)
- Folder-scoped rules: [`.agents/rules/`](.agents/rules/)
- Specialized agents: [`.agents/agents/`](.agents/agents/)
- Film creation skill: [`.agents/skills/mde/SKILL.md`](.agents/skills/mde/SKILL.md)
- Software development skill: [`.agents/skills/logiciel-motion-studio/SKILL.md`](.agents/skills/logiciel-motion-studio/SKILL.md)
- Codex / hook config: [`.agents/hooks.json`](.agents/hooks.json)

Local Windows NTFS junctions `.claude` and `.codex` point directly to `.agents/` and are ignored by Git.
