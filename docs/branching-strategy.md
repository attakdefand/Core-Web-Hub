# Branching Strategy

This document outlines the branching strategy for the Core Web project, following GitFlow workflow principles adapted for our specific needs.

## Branch Overview

### Main Branches

1. **main** - Production-ready code
   - Contains code that is currently running in production
   - Protected branch with strict merge requirements
   - Only accepts merges from `staging` branch after thorough testing

2. **develop** - Integration branch for ongoing development
   - Contains completed features that are ready for the next release
   - All feature branches are merged here for integration testing
   - Protected branch with code review requirements

3. **staging** - Pre-production environment
   - Mirror of production environment for final testing
   - Code is deployed here before going to production
   - Only accepts merges from `develop` after integration testing

### Supporting Branches

4. **feature/*` - Feature development branches
   - Created from `develop` for new features
   - Merged back to `develop` when feature is complete
   - Named using the pattern: `feature/feature-name`
   - Example: `feature/user-authentication`

5. **release/vX.X.X** - Release preparation branches
   - Created from `develop` when preparing for a new release
   - Used for final bug fixes and release preparations
   - Merged to both `main` and `develop` when ready
   - Named using semantic versioning: `release/v1.2.0`

6. **hotfix/*` - Emergency production fixes
   - Created from `main` for critical production issues
   - Merged directly to `main` and `develop`
   - Named using the pattern: `hotfix/hotfix-name`
   - Example: `hotfix/security-patch`

## Workflow

### Feature Development

1. Create a feature branch from `develop`:
   ```bash
   git checkout develop
   git checkout -b feature/new-feature-name
   ```

2. Develop the feature and commit changes

3. Push the feature branch to remote:
   ```bash
   git push origin feature/new-feature-name
   ```

4. Create a Pull Request from `feature/new-feature-name` to `develop`

5. After code review and approval, merge to `develop`

### Release Process

1. Create a release branch from `develop`:
   ```bash
   git checkout develop
   git checkout -b release/v1.2.0
   ```

2. Perform final testing and bug fixes on release branch

3. Update version numbers and documentation

4. Create Pull Requests:
   - From `release/v1.2.0` to `main`
   - From `release/v1.2.0` to `develop` (to include last-minute fixes)

5. After merging to `main`, create and push a tag:
   ```bash
   git checkout main
   git tag -a v1.2.0 -m "Release version 1.2.0"
   git push origin v1.2.0
   ```

### Hotfix Process

1. Create a hotfix branch from `main`:
   ```bash
   git checkout main
   git checkout -b hotfix/critical-bug-fix
   ```

2. Implement the fix and test thoroughly

3. Push the hotfix branch:
   ```bash
   git push origin hotfix/critical-bug-fix
   ```

4. Create Pull Requests:
   - From `hotfix/critical-bug-fix` to `main`
   - From `hotfix/critical-bug-fix` to `develop`

5. After merging to `main`, create and push a tag:
   ```bash
   git checkout main
   git tag -a v1.1.1 -m "Hotfix version 1.1.1"
   git push origin v1.1.1
   ```

## Branch Protection Rules

The following branches have protection rules configured:

### Main Branch Protection
- Required status checks must pass (CI, CodeQL, security audit, formatting)
- Pull request reviews required (at least 1 approval)
- Dismiss stale pull request approvals when new commits are pushed
- Require review from Code Owners
- Require branches to be up to date before merging
- Require linear history
- Include administrators in restrictions
- Allow force pushes: None
- Allow deletions: No

### Develop Branch Protection
- Required status checks must pass (CI, CodeQL, security audit)
- Pull request reviews required (at least 1 approval)
- Require branches to be up to date before merging
- Require linear history

### Staging Branch Protection
- Required status checks must pass (CI, CodeQL, security audit)
- Pull request reviews required (at least 2 approvals)
- Require branches to be up to date before merging
- Require linear history

## Naming Conventions

### Feature Branches
- Format: `feature/descriptive-name`
- Use lowercase letters and hyphens
- Examples: `feature/user-authentication`, `feature/api-rate-limiting`

### Release Branches
- Format: `release/vX.X.X`
- Use semantic versioning
- Examples: `release/v1.0.0`, `release/v2.1.3`

### Hotfix Branches
- Format: `hotfix/descriptive-name`
- Use lowercase letters and hyphens
- Examples: `hotfix/security-patch`, `hotfix/database-connection-fix`

## Best Practices

1. **Keep branches short-lived** - Merge feature branches as soon as they're ready
2. **Regular sync with develop** - Rebase or merge `develop` into feature branches regularly
3. **Descriptive commit messages** - Follow conventional commit format
4. **Squash commits** - Squash feature branch commits when merging to `develop`
5. **Delete merged branches** - Remove feature/hotfix branches after merging
6. **Use Pull Requests** - Never push directly to protected branches

## Tools and Automation

### GitHub Actions
- CI workflow runs on all branches
- CodeQL analysis on `main`, `develop`, and `staging`
- Security audit on `main`, `develop`, and `staging`
- Formatting checks on all branches

### Dependabot
- Automatically creates PRs for dependency updates
- Merges to `develop` after CI checks pass

## Troubleshooting

### Common Issues

1. **Merge conflicts**
   - Sync with target branch regularly
   - Resolve conflicts early in the development process

2. **Failing status checks**
   - Ensure all tests pass locally before pushing
   - Check CI logs for specific failure reasons

3. **Branch protection restrictions**
   - Follow the required workflow
   - Request administrator assistance for emergency situations

### Emergency Procedures

1. **Critical production issue**
   - Create hotfix branch immediately
   - Follow hotfix workflow
   - Communicate with team about the issue

2. **Broken main branch**
   - Revert the problematic commit
   - Create a hotfix branch for proper fix
   - Update team on status

## References

- [GitFlow Workflow](https://nvie.com/posts/a-successful-git-branching-model/)
- [GitHub Flow](https://guides.github.com/introduction/flow/)
- [Conventional Commits](https://www.conventionalcommits.org/)
- [Semantic Versioning](https://semver.org/)