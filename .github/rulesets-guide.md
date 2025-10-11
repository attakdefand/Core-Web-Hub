# GitHub Rulesets Configuration Guide

This document explains GitHub Rulesets and how to configure them for the Core Web repository to enhance security and code quality.

## What are GitHub Rulesets?

GitHub Rulesets are a feature that allows repository administrators to define rules that govern how contributors can interact with a repository. They provide an additional layer of control beyond branch protection rules, offering more granular and flexible policy enforcement.

## Benefits of Rulesets

1. **Enhanced Security**: Prevent accidental or malicious changes to critical files
2. **Workflow Enforcement**: Ensure consistent development practices
3. **Compliance**: Meet organizational or regulatory requirements
4. **Granular Control**: More detailed control than traditional branch protection

## Types of Rulesets

### 1. Commit Rules
- Require signed commits
- Restrict commit author email patterns
- Prevent commits with specific patterns

### 2. File Path Rules
- Restrict who can modify specific files or directories
- Prevent deletion of critical files
- Control file extension usage

### 3. Metadata Rules
- Require specific labels on pull requests
- Enforce pull request title patterns
- Require specific topics on issues

### 4. Pull Request Rules
- Require specific reviewers
- Enforce merge queue usage
- Require deployment status checks

## Recommended Rulesets for Core Web

### 1. Commit Signing Ruleset
```
Name: Require Signed Commits
Target: Branches (main)
Rules:
  - Commit signature: Required
```

### 2. Critical File Protection Ruleset
```
Name: Protect Critical Files
Target: Branches (main)
Rules:
  - File path restriction:
    - Paths: 
      - Cargo.lock
      - Cargo.toml
      - .github/workflows/*
      - configs/*
    - Restriction: Only specific teams/users can modify
```

### 3. Security File Protection Ruleset
```
Name: Protect Security Files
Target: Branches (main)
Rules:
  - File path restriction:
    - Paths:
      - SECURITY.md
      - .github/dependabot.yml
    - Restriction: Only security team can modify
```

### 4. Documentation Ruleset
```
Name: Documentation Standards
Target: Branches (*)
Rules:
  - File path restriction:
    - Paths:
      - docs/*
      - *.md
    - Required reviewers: Documentation team (if exists)
```

## How to Configure Rulesets

### Step 1: Access Rulesets Settings
1. Go to your GitHub repository
2. Navigate to **Settings**
3. In the left sidebar, under "Code and automation", click **Rules** (or **Rulesets**)

### Step 2: Create a New Ruleset
1. Click **New ruleset**
2. Enter a name for your ruleset (e.g., "Require Signed Commits")
3. Add a description (optional but recommended)
4. Select the target:
   - **Branches**: Apply to specific branches
   - **Tags**: Apply to tags
   - **Push**: Apply to pushes

### Step 3: Configure Rules
1. Click **Add rule** to add a rule to your ruleset
2. Select the type of rule you want to add
3. Configure the rule parameters:
   - For commit signature: Select "Required"
   - For file path restrictions: Specify paths and restrictions
   - For metadata rules: Define patterns or requirements

### Step 4: Set Enforcement Status
1. Choose the enforcement status:
   - **Active**: Ruleset is enforced
   - **Evaluate**: Ruleset is evaluated but not enforced (recommended for testing)
   - **Disabled**: Ruleset is disabled
2. Click **Save** to create the ruleset

## Example Ruleset Configurations

### Example 1: Require Signed Commits
```
Ruleset Name: Require Signed Commits
Target: Branches
Branch Name: main
Rules:
  - Commit signature: Required
Enforcement Status: Active
```

See also: [commit-signature-ruleset.json](commit-signature-ruleset.json) for a JSON template.

### Example 2: Protect Configuration Files
```
Ruleset Name: Protect Configuration Files
Target: Branches
Branch Name: main
Rules:
  - File path restriction:
    - Paths:
      - configs/*
      - .env.example
    - Restriction: Only repository administrators
Enforcement Status: Active
```

See also: [critical-files-ruleset.json](critical-files-ruleset.json) for a JSON template.

### Example 3: Documentation Review Requirement
```
Ruleset Name: Documentation Review
Target: Branches
Branch Name: *
Rules:
  - File path inclusion:
    - Paths:
      - docs/*
      - *.md
  - Required reviewers:
    - Minimum reviewers: 1
    - Teams: documentation-maintainers (if exists)
Enforcement Status: Active
```

## Best Practices for Rulesets

### 1. Start with Evaluation Mode
- Begin with "Evaluate" enforcement status
- Monitor the impact before fully enforcing
- Gradually transition to "Active" status

### 2. Use Descriptive Names
- Give rulesets clear, descriptive names
- Include purpose and scope in the name
- Example: "Require Signed Commits - Main Branch"

### 3. Document Your Rulesets
- Maintain documentation of all rulesets
- Explain the purpose and rationale
- Update documentation when rulesets change

### 4. Regular Review
- Periodically review ruleset effectiveness
- Update rulesets as project needs change
- Remove obsolete rulesets

### 5. Granular Targeting
- Use specific branch names when possible
- Apply rulesets only where needed
- Avoid overly broad rulesets that might block legitimate work

## Rulesets vs Branch Protection Rules

| Feature | Branch Protection Rules | Rulesets |
|---------|------------------------|----------|
| Scope | Branch-specific | Repository-wide or targeted |
| Configuration | Limited to branches | Branches, tags, pushes |
| Rules | Predefined set | Flexible, customizable |
| Enforcement | Binary (on/off) | Multiple statuses (active, evaluate, disabled) |
| Migration | Manual | Can migrate from branch protection |

## Implementation Plan for Core Web

### Phase 1: Essential Rulesets
1. **Commit Signature Requirement**
   - Target: main branch
   - Rule: Require signed commits
   - Status: Evaluate (initially)

2. **Critical File Protection**
   - Target: main branch
   - Rule: Restrict modification of critical files
   - Status: Evaluate (initially)

### Phase 2: Advanced Rulesets
1. **Documentation Standards**
   - Target: All branches
   - Rule: Require documentation review
   - Status: Evaluate (initially)

2. **Security File Protection**
   - Target: main branch
   - Rule: Restrict modification of security files
   - Status: Active

### Phase 3: Optimization
1. Review evaluation results
2. Transition from Evaluate to Active status
3. Fine-tune ruleset configurations
4. Add team-based restrictions where applicable

## Troubleshooting Common Issues

### Issue 1: Ruleset Blocking Legitimate Changes
**Solution**: 
- Check ruleset configuration
- Verify target branches are correct
- Consider using "Evaluate" mode to test

### Issue 2: Conflicts with Branch Protection Rules
**Solution**:
- Review both ruleset and branch protection rules
- Ensure they complement rather than conflict
- Adjust ruleset scope if needed

### Issue 3: Ruleset Not Applying
**Solution**:
- Verify enforcement status is "Active"
- Check target branch names match exactly
- Confirm user has appropriate permissions

## Conclusion

GitHub Rulesets provide powerful capabilities for enforcing policies and protecting your repository. For the Core Web project, implementing rulesets for commit signatures and critical file protection will enhance security while maintaining development flexibility.

Start with evaluation mode to understand the impact, then gradually enforce the rulesets that provide the most value for your project.