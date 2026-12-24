# Maintenance Guide

## Creating a New Release

To publish a new version of the Oxstyle extension for Zed, you need to submit a PR to the official Zed extensions repository.

### Steps

1. **Merge the latest release PR** in https://github.com/oxstyle/oxstyle-zed/pulls
   - The Release workflow updates `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` and `extension.toml`

2. **Create a PR to the Zed extensions repository**:
   - Fork https://github.com/zed-industries/extensions if you haven't already
   - Clone your fork locally
   - Update the `oxstyle-lsp` extension submodule to point to the latest commit from this repository
     - General steps for those unfamiliar with submodules:
       1. Open your forked repository.
       2. `cd extensions/oxstyle-lsp`
       3. `git fetch origin && git pull origin`
       4. `cd ../../`
       5. `git -C extensions/oxstyle-lsp checkout <oxstyle-zed-commit-sha-to-release>`
       6. Manually edit `extensions.toml` with the new oxstyle-zed version.
       7. `git add extensions.toml extensions/oxstyle-lsp`
       8. `git commit -m 'Update oxstyle-lsp to v<oxstyle-zed-version>'`
       9. `git push --set-upstream origin oxstyle-v<oxstyle-zed-version>`
   - Create a PR with your changes

The PR should:

- Update the submodule reference to point to the new version
- Include a clear description of what changed
- Follow the Zed extensions repository's contribution guidelines
