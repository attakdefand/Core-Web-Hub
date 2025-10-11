# GitHub Rulesets Configuration

This directory contains example configuration files for GitHub Rulesets that can be applied to the Core Web repository.

## What are Rulesets?

GitHub Rulesets provide enhanced policy enforcement capabilities beyond traditional branch protection rules. They allow repository administrators to define rules that govern how contributors can interact with a repository.

## Configuration Files

### 1. commit-signature-ruleset.json
- Requires all commits to be signed
- Applies to the main branch
- Initially set to "evaluate" mode for testing

### 2. critical-files-ruleset.json
- Protects critical repository files from unauthorized changes
- Restricts modifications to configuration, workflow, and security files
- Includes bypass actors for repository administrators

## How to Use

These JSON files serve as templates for creating rulesets in the GitHub repository settings:

1. Go to your repository's Settings
2. Navigate to "Rules" or "Rulesets" under "Code and automation"
3. Click "New ruleset"
4. Use the configurations in these files as reference when creating your rulesets

## Important Notes

- These files are examples only and cannot be directly imported into GitHub
- You'll need to manually configure the rulesets using the GitHub UI
- Adjust the configurations based on your specific requirements
- Consider starting with "evaluate" enforcement status before moving to "active"

## Documentation

For detailed information about GitHub Rulesets, see:
- [Rulesets Guide](../rulesets-guide.md)
- [GitHub's Rulesets Documentation](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)