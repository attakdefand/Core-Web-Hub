# Branch Protection and Security Guide

This guide explains the branch protection rules and security measures implemented in the Core Web repository.

## Overview

Branch protection rules are essential for maintaining code quality, security, and stability in collaborative software development. This repository implements comprehensive branch protection for the main branch and provides guidelines for feature branches.

## Main Branch Protection Rules

### Required Status Checks

The main branch requires the following status checks to pass before merging:

1. **CI Workflow** (`ci.yml`)
   - Builds the project with `cargo build --verbose`
   - Runs all tests with `cargo test --verbose`

2. **CodeQL Analysis** (`codeql.yml`)
   - Static code analysis for security vulnerabilities
   - Runs on every push and pull request

3. **Security Audit** (`security-audit.yml`)
   - Checks for known vulnerabilities in dependencies
   - Runs `cargo audit` to identify security issues

4. **Formatting Check** (`formatting.yml`)
   - Ensures consistent code formatting with `cargo fmt`
   - Runs Clippy for code quality checks

5. **Cross-Platform Tests** (`cross-platform.yml`)
   - Tests the project on Ubuntu, Windows, and macOS
   - Tests with both stable and beta Rust versions

### Required Pull Request Reviews

- At least one approved review is required
- Stale approvals are dismissed when new commits are pushed
- Code owners are automatically requested for review
- All conversations must be resolved before merging

### Additional Protection Settings

- Branch must be up to date before merging
- Linear history is required (no merge commits allowed directly)
- Force pushes are denied
- Deletions are denied
- Administrators are included in restrictions

## Feature Branch Protection

For important feature branches, consider implementing:

- Linear history requirement
- No force pushes
- No deletions

## Release Branch Protection

For release branches (e.g., `release/*`):

- Require at least 2 approved reviews
- All status checks must pass
- Branch must be up to date before merging
- No force pushes or deletions allowed
- Administrators included in restrictions

## Implementation Steps

To implement these branch protection rules in GitHub:

1. Navigate to your repository on GitHub
2. Go to Settings > Branches
3. Click "Add rule"
4. Set branch name pattern to `main`
5. Configure the following settings:

### Protection Rule Configuration

```
Branch name pattern: main
Protect matching branches: ✓

Require status checks to pass before merging: ✓
  Status checks:
    - ci.yml
    - codeql.yml
    - security-audit.yml
    - formatting.yml
    - cross-platform.yml
Require branches to be up to date before merging: ✓

Require pull request reviews before merging: ✓
  Required approving reviews: 1
  Dismiss stale pull request approvals when new commits are pushed: ✓
  Require review from Code Owners: ✓
  Require conversation resolution before merging: ✓

Require status checks to pass before merging: ✓
Require branches to be up to date before merging: ✓

Require linear history: ✓
Include administrators: ✓
Allow force pushes: ✗
Allow deletions: ✗
Restrict who can push to matching branches: (optional)
```

6. Click "Create" to save the branch protection rule

## CODEOWNERS Integration

The repository includes a `.github/CODEOWNERS` file that automatically requests reviews from code owners based on the files changed in a pull request.

## Security Features

In addition to branch protection, the repository implements:

1. **Dependabot Alerts**
   - Automated notifications of vulnerable dependencies
   - Configuration in `.github/dependabot.yml`

2. **Code Scanning**
   - Static analysis with CodeQL
   - Configuration in `.github/workflows/codeql.yml`

3. **Security Audits**
   - Dependency vulnerability scanning
   - Configuration in `.github/workflows/security-audit.yml`

4. **Security Policy**
   - Vulnerability reporting process
   - Documented in `SECURITY.md`

## 🛡️ Repository Security

This repository implements several security measures:

- **Branch Protection**: Main branch requires status checks and code reviews
- **Automated Security Scanning**: CodeQL and dependency scanning
- **Security Audits**: Regular vulnerability scanning
- **Secure Development Practices**: Following Rust security guidelines

For detailed information about our security practices, see [SECURITY.md](SECURITY.md).

## GitHub Rulesets

GitHub Rulesets provide an additional layer of security and policy enforcement beyond traditional branch protection rules. For information on configuring rulesets for this repository, see the [Rulesets Guide](../.github/rulesets-guide.md).

## Best Practices

1. **Keep Protection Rules Updated**
   - Add new workflows to required status checks
   - Update CODEOWNERS when team structure changes

2. **Regular Security Reviews**
   - Monitor Dependabot alerts
   - Review security audit results
   - Update dependencies regularly

3. **Access Control**
   - Limit administrator access
   - Use teams for permission management
   - Regularly review collaborator access

4. **Documentation**
   - Keep this guide updated
   - Document any changes to protection rules
   - Maintain clear contributing guidelines

## Troubleshooting

### Common Issues

1. **Pull Request Blocked**
   - Ensure all required status checks are passing
   - Verify the branch is up to date with main
   - Check that all required reviews are approved

2. **Status Checks Not Appearing**
   - Verify workflows are correctly configured
   - Check that workflows are running on the correct events
   - Ensure workflow files are in the correct location

3. **Permission Issues**
   - Confirm user has appropriate repository permissions
   - Check if administrators are included in restrictions
   - Verify team permissions if using team-based access

### Verification

Use the verification script in `scripts/verify-branch-protection.sh` to check if protection rules are properly configured.

## Conclusion

These branch protection rules and security measures ensure that all changes to the main branch are thoroughly tested, reviewed, and secure. They provide a strong foundation for collaborative development while maintaining the quality and stability of the codebase.