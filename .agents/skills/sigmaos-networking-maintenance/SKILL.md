---
name: sigmaos-networking-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-networking.
---

# SigmaOS-networking — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-networking` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-networking` |
| **Kebab** | `networking` |
| **Description** | SigmaOS networking stack and protocol implementations |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | Utilities |
| **Language** | rust |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | "networking", "sigmaos-networking" |
| **Depends on** | "SigmaOS-kernel" |

## 2. Current Status

- **Working State:** Implemented — see STATUS.md
- **Maturity:** Implemented
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration
- **CI Workflows:** ci.yml, component-ci.yml, repository-hygiene.yml
- **Git State:** `main` @ 5835eb2; uncommitted changes present

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Component-Specific Rules
- **Fail-Closed Defaults:** Default inbound firewalling to deny, sanitize all DNS/Netplan/DHCP/VPN inputs, and enforce `0600` on key/credential files.
- **Protocol & Socket Hygiene:** Validate hostnames, ports, CIDRs, and routes before applying; support `--dry-run` and `--json` diagnostics.
- **Least Privilege:** Drop unnecessary capabilities and avoid leaking tokens or secrets in logs.

### SigmaOS & Debian Engineering Principles
- **Architecture & Design:** SOLID (SRP, OCP, LSP, ISP, DIP), GRASP, Separation of Mechanism & Policy, Law of Demeter, CQS/CQRS, Composition over Inheritance, Gall's Law, Power of Ten, Deutsch Limit, and Rule of Three.
- **Code Quality & Safety:** `#![forbid(unsafe_code)]`, `#![deny(clippy::all)]`, DRY/KISS/YAGNI, Boy Scout Rule, Zero-Copy where practical, Fail-Fast errors, Secure Defaults, and SigmaOS-only identity (`GPL-3.0-or-later`).
- **Testing & CI/CD:** Deterministic unit + `tests/` CLI integration tests following Arrange-Act-Assert (AAA) and FIRST, including failure-path tests.


### 3.3 Build & Test Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| GNU coreutils | CLI utilities | Multiple repos exist | `--json` output, deterministic exit codes | Add `--json` to all CLI tools |

## 5. Verification Gate (before any commit)

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-networking`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-networking-maintenance/SKILL.md
Load: skills/sigmaos-networking-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
