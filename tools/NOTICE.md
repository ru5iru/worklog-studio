# Tooling provenance

check_repository.py and test_checker.py are adapted/copied from the owner's explicitly invoked project-architect skill, version 1.1.0, declared MIT. They are development tooling, not product runtime dependencies. Their structural checks do not prove product correctness or owner approval.

Project-specific check_project.py, render_roadmap.py, check_environment.py and test_project.py were authored for this starter. The generator/authoring scripts are not part of the delivered repository.

The copied checker was adapted for Windows path semantics: --skill-dir rejects POSIX absolute paths, Windows drive/rooted/UNC paths and traversal on every host. The supplied POSIX-root regression test exposed the original host-dependent check during this Windows baseline verification.


The Worklog Studio requirements revision adds an explicit --allow-project-rename option for previous-plan comparison. It permits only an owner-approved display-name change; task namespace/history checks remain strict. Project checks now use dependency-ordered brownfield validation and exclude archived original Markdown from active relative-link interpretation. Added regression tests cover the approved-name exception and retained namespace/history checks.
