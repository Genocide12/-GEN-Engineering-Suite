# Skills for working on GenSolid

Skills for contributors and their coding assistants: claiming work, writing and watching a pull request, and the rules for each area of the code. Each folder is one skill in the [Agent Skills](https://agentskills.io) format. `AGENTS.md` routes to them.

Coding assistants that read project skills from `.agents/skills/` find them here. `.claude/skills` is a symlink to this folder. On Windows, enable symlinks (Developer Mode, then `git config core.symlinks true`) or point the tool at this folder.

These are not built into the app. The skills for agents that model through GenSolid's MCP server are in [`skills/`](../../skills/README.md).

| Skill | Loads when the agent |
|---|---|
| [`gensolid-contributing`](gensolid-contributing/SKILL.md) | helps someone set up a fork, choose and claim an issue, and submit a contribution for review; the rules every PR follows |
| [`gensolid-file-pr`](gensolid-file-pr/SKILL.md) | opens or updates a pull request: the title, the body, the template lines the checks read, screenshots for UI changes |
| [`gensolid-babysit-pr`](gensolid-babysit-pr/SKILL.md) | has pushed a pull request: the local check, waiting for CI and the review bot, reading results, fixing real findings |
| [`gensolid-full-stop`](gensolid-full-stop/SKILL.md) | is asked to take a change all the way to a pull request ready for review, with nobody watching; never merges |
| [`gensolid-takeover`](gensolid-takeover/SKILL.md) | finishes someone else's pull request or stalled claim and keeps their credit |
| [`gensolid-modernize`](gensolid-modernize/SKILL.md) | brings an old pull request up to date and decides whether to keep, rework or close it |
| [`solidcraft-ground-rules`](solidcraft-ground-rules/SKILL.md) | adds a dependency, asset or wording: independence, licences, attribution, the product name |
| [`gensolid-crash-safety`](gensolid-crash-safety/SKILL.md) | writes non-test Rust, handles hostile input or investigates a crash report |
| [`gensolid-commands`](gensolid-commands/SKILL.md) | adds a command or decides which crate code belongs in |
| [`gensolid-layers`](gensolid-layers/SKILL.md) | decides whether code goes in GenSolid or solidcore (kernel, ops), or works on kernel or geometry code |
| [`gensolid-ui`](gensolid-ui/SKILL.md) | adds a dialog, panel, camera input, icon or colour |
| [`gensolid-shared-controls`](gensolid-shared-controls/SKILL.md) | changes selection, picking, keys or a tool's start and finish, or wants a new option: shared controls, and options in the tool's panel |
| [`gensolid-ui-text`](gensolid-ui-text/SKILL.md) | adds a label, message or translation |
| [`gensolid-file-formats`](gensolid-file-formats/SKILL.md) | changes what a design saves, or touches import and export |
| [`gensolid-preferences`](gensolid-preferences/SKILL.md) | adds a setting or changes a default |
| [`gensolid-kernel-rules`](gensolid-kernel-rules/SKILL.md) | changes geometry, solidcore or a test expectation: one implementation, no fix flags, no new refusals of valid input, test changes with a derivation |
| [`gensolid-repro-first`](gensolid-repro-first/SKILL.md) | fixes a bug seen only on some machines (an OS, graphics driver, display scaling, the updater): evidence from a released build, a fix scoped to that condition |
| [`gensolid-tests`](gensolid-tests/SKILL.md) | places or runs tests |
| [`gensolid-performance`](gensolid-performance/SKILL.md) | works on slow code, the window thread or the wasm build |
| [`gensolid-packaging`](gensolid-packaging/SKILL.md) | prepares a release or changes packages |
| [`gensolid-agent-tools`](gensolid-agent-tools/SKILL.md) | runs the app, drives the control channel or changes MCP tools |

`gensolid-file-pr`, `gensolid-babysit-pr` (with its `pr-wait` watcher), `gensolid-full-stop`, `gensolid-takeover` and `gensolid-modernize` are adapted from [tstack](https://github.com/t3dotgg/tstack) by Theo Browne, MIT licence ([LICENSE-tstack](LICENSE-tstack)).
