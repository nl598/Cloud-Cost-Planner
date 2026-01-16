# Declarative Cloud Cost Planner

A CLI tool that estimates the monthly cost of cloud infrastructure and the financial impact of proposed changes.

## What this project does

- Takes **declarative infrastructure definitions** (JSON)
- Estimates monthly costs for:
  - Compute (VMs)
  - Storage
  - Network egress
- Compares current vs desired state
- Outputs a cost impact report

This mirrors how cloud administrators evaluate infrastructure changes before deployment.

---

## Why this matters for Cloud Admins

Cloud administrators frequently answer questions like:

- "How much will this change cost?"
- "What is driving our cloud spend?"
- "Is this resize reasonable?"

This tool models that decision-making process explicitly.

---

## How this maps to real cloud work

| Project Concept            | Real Cloud Equivalent               |
|---------------------------|-------------------------------------|
| JSON infrastructure state | ARM / Bicep / Terraform plans       |
| Cost estimation           | Azure Pricing Calculator            |
| Diff analysis             | Change review / architecture review |
| Explicit assumptions      | Real-world cost modeling             |

---

## AZ-104 Skill Mapping

| AZ-104 Domain                     | Demonstrated Here                         |
|----------------------------------|-------------------------------------------|
| Manage Azure compute             | VM sizing & lifecycle modeling            |
| Manage storage accounts          | Storage cost estimation                   |
| Monitor and optimize costs       | Cost impact analysis                      |
| Governance and planning          | Pre-deployment cost evaluation            |

This project intentionally avoids real Azure APIs to focus on **core reasoning skills** tested in AZ-104.

---

## Usage

```bash
cargo run -- current.json desired.json
