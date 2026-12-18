# Workflows

`actions.lock` is GitHub's [workflow dependency lockfile](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles). When a `uses:` line is added, removed or changed, regenerate it at the repository root with the `gh actions-lock` extension and commit it with the change:

    gh extension install github/gh-actions-lock
    gh actions-lock
