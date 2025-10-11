# Branch Protection Rules Configuration

This document outlines the recommended branch protection rules for the Core Web repository to ensure code quality, security, and stability.

## Main Branch Protection Rules

### Required Status Checks

The following status checks should be required before merging to the `main` branch:

1. **CI Workflow**
   - Status check: `ci.yml`
   - Require branches to be up to date before merging

2. **CodeQL Analysis**
   - Status check: `codeql.yml`
   - Require branches to be up to date before merging

3. **Security Audit**
   - Status check: `security-audit.yml`
   - Require branches to be up to date before merging

4. **Formatting Check**
   - Status check: `formatting.yml`
   - Require branches to be up to date before merging

5. **Cross-Platform Tests**
   - Status check: `cross-platform.yml`
   - Require branches to be up to date before merging

### Required Pull Request Reviews

- Require pull request reviews before merging
- Require at least 1 approved review
- Dismiss stale pull request approvals when new commits are pushed
- Require review from Code Owners (if CODEOWNERS file exists)

### Additional Branch Protection Settings

- Require status checks to pass before merging
- Require branches to be up to date before merging
- Require linear history
- Include administrators in restrictions
- Allow force pushes: None
- Allow deletions: No
- Restrict who can push: None (or specify specific users/teams)

## Feature Branch Protection Rules

For important feature branches, consider:

- Require linear history
- Allow force pushes: None
- Allow deletions: No

## Release Branch Protection Rules

For release branches (e.g., `release/*`):

- Require pull request reviews before merging
- Require at least 2 approved reviews
- Require status checks to pass before merging
- Require branches to be up to date before merging
- Require linear history
- Include administrators in restrictions
- Allow force pushes: None
- Allow deletions: No

## Implementation Instructions

To implement these branch protection rules:

1. Go to your GitHub repository
2. Navigate to Settings > Branches
3. Click "Add rule" 
4. Set the branch name pattern (e.g., `main` for main branch)
5. Configure the settings as outlined above
6. Save the branch protection rule

## CODEOWNERS File

Consider creating a CODEOWNERS file to automatically request reviews from code owners:

```
# Default owners
* @your-github-username

# Core modules
/apps/core-web/ @your-github-username
/crates/core-analytics/ @your-github-username
/crates/core-security/ @your-github-username
```

## Required Conversation Resolution

- Require conversation resolution before merging
- All conversations on code must be resolved before a pull request can be merged

## Commit Signing

Consider requiring signed commits for additional security:

- Require signed commits
- All commits must be signed before they can be merged