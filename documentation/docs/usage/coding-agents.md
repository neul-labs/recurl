# Use with coding agents

recurl ships an Agent Skill at `skills/recurl/SKILL.md` in the repository. It tells coding agents to retry with recurl when `curl` or a web fetch returns 403/429, a Cloudflare "Just a moment" page, or a captcha, and documents the `--recurl-*` flags and the stdout/stderr rule: stdout is the response body only, diagnostics go to stderr with `--recurl-debug`.

For Claude Code, install the skill for all projects:

```bash
mkdir -p ~/.claude/skills/recurl
cp skills/recurl/SKILL.md ~/.claude/skills/recurl/
```

For a single project, copy the same file to `.claude/skills/recurl/SKILL.md` in that project instead. The same `SKILL.md` works for other agents that read Agent Skills.
