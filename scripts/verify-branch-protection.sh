#!/bin/bash

# Script to verify branch protection setup
# This script provides guidance on checking if branch protection is properly configured
# Note: This script is intended to be run in a Unix-like environment (WSL, Linux, macOS)
# It will not work in Windows PowerShell

echo "=== Core Web Branch Protection Verification ==="
echo

echo "To verify branch protection is properly configured, follow these steps:"
echo

echo "1. Go to your GitHub repository page"
echo "2. Navigate to Settings > Branches"
echo "3. Check if a branch protection rule exists for 'main' branch"
echo

echo "The branch protection rule should include:"
echo "  - Require status checks to pass before merging"
echo "  - Require branches to be up to date before merging"
echo "  - Require pull request reviews before merging"
echo "  - Require at least 1 approved review"
echo "  - Dismiss stale pull request approvals when new commits are pushed"
echo "  - Require review from Code Owners"
echo "  - Require linear history"
echo "  - Include administrators"
echo "  - Do not allow force pushes"
echo "  - Do not allow deletions"
echo

echo "Required status checks that should be enabled:"
echo "  - CI (ci.yml)"
echo "  - CodeQL (codeql.yml)"
echo "  - Security Audit (security-audit.yml)"
echo "  - Formatting (formatting.yml)"
echo "  - Cross-Platform Tests (cross-platform.yml)"
echo

echo "4. Navigate to Settings > General"
echo "5. Under 'Features', ensure:"
echo "  - Issues: Enabled"
echo "  - Projects: Enabled"
echo "  - Wiki: Disabled (we use documentation in repo)"
echo "  - Allow merge commits: Enabled"
echo "  - Allow squash merging: Enabled"
echo "  - Allow rebase merging: Disabled (optional)"
echo

echo "6. Navigate to Settings > Webhooks & Events"
echo "7. Ensure security-related webhooks are configured if needed"
echo

echo "8. Navigate to Settings > Security & analysis"
echo "9. Ensure all security features are enabled:"
echo "  - Dependabot alerts: Enabled"
echo "  - Dependabot security updates: Enabled"
echo "  - GitHub Advanced Security: Enabled (if available)"
echo

echo "Branch protection verification complete."
echo "If any settings are missing, please configure them as described above."
echo
echo "Note: This script is intended for Unix-like environments (WSL, Linux, macOS)."
echo "In Windows, please follow the steps manually in your GitHub repository settings."