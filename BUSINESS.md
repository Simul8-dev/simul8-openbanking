# Simul8:Openbanking - Business Requirements & Functionality

> Audience: product owners, business analysts, and anyone evaluating what
> Simul8:Openbanking **does for the business**. For architecture read `README.md`;
> for wire-level detail read `DESIGN.md`.

## 1. Business Purpose

- Run an open-finance recipient journey against a simulated FDX v6 provider.
- Read accounts, transactions and payment networks with no live provider.
- Initiate a money movement and get an accepted or rejected answer.

## 2. Business Scope (What the Service Provides)

| Capability | What it does |
|---|---|
| FDX accounts | Serves a seeded customer's accounts, detail and transactions |
| Payment networks | Serves the seeded account's payment networks |
| Consent | Serves and revokes a consent grant |
| Transfer | Initiates a money movement and answers accepted/rejected |

### What the service does NOT own

| Concern | Owner |
|---|---|
| The recipient consent registry | openfin8:* recipient side |
| The provider's grant ledger | openfin8:* provider side |
| The OAuth ceremony | Sentin8:Auth |

## 3. Business Capabilities

| Area | Business rule |
|---|---|
| Wire fidelity | The FDX v6 field vocabulary the recipient reads |
| Seeded world | One deterministic customer and chequing account |
| Determinism | The same request always answers the same document |

## 4. Business Events (Outbound)

| Event | When it fires |
|---|---|
| `simul8:openbanking:account:served` | An FDX account is read |
| `simul8:openbanking:consent:revoked` | A consent is revoked |

## 5. Business Rules & Invariants

1. Every FDX document is deterministic.
2. An unknown account is 404.
3. A malformed transfer scene is refused.

## 6. Target-User Roles & Use Cases

| Persona | Use case |
|---|---|
| Open-finance developer | Prove the recipient journey end to end |
| QA engineer | Reproduce a consent revocation |
| Operator | Script a rejected transfer for a test environment |

## 7. KPIs / Success Criteria

- A recipient reads the seeded accounts with no live provider.
- A consent revocation is reproducible.

## 8. Dependencies & Reliance on Other Services

| Reliance | Service |
|---|---|
| Store, RLS, outbox | PostgreSQL schema `openbanking` |
| Management surface | simul8::runtime |

## 9. Acceptance Criteria

1. The FDX accounts, transactions and payment networks endpoints serve the seeded
   customer.
2. The consent endpoint reports an active grant and revokes on PUT.
3. The transfer endpoint answers accepted or rejected per the scene.

## 10. Open Business Questions

- Which OBL (UK/EU) provider routes an environment needs next.
