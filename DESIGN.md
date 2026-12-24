# Simul8:Openbanking - Detailed Design Document

## 1. Scope & Context

Simul8:Openbanking owns the outside-world provider surface the open-finance
vertical's data-recipient journey reads (design of record
`../../../design/sentin8-simul8-simulators-design.md` §2.3 DATA-6). It owns the
FDX v6 provider surface and the seeded customer, and the simulator records,
scenario store, run log and audit journal in schema `openbanking`.

It explicitly does NOT own:

| Concern | Owner |
|---|---|
| The recipient consent registry | openfin8:* recipient side |
| The provider's grant ledger | openfin8:* provider side |
| The OAuth ceremony | Sentin8:Auth |
| The provider profile configuration | the environment (Sentin8:Sys config) |

### System Context

```mermaid
graph TD
    ENV["environment config (provider profile)"] -->|"fdx_base_url"| C["Simul8:Openbanking"]
    RECIP["openfin8:* recipient"] -->|"FDX v6 wire"| C
    C --> DB[("PostgreSQL schema `openbanking`")]
```

## 2. Runtime Architecture

```mermaid
graph TD
    subgraph "simul8-openbanking"
        R["server::routes"] --> F["fdx"]
        F --> H["handlers::record_simulated"]
        H --> RT["simul8::runtime"]
    end
    RT --> DB[("openbanking.* tables")]
```

### Request lifecycle - the recipient reads accounts

```mermaid
sequenceDiagram
    participant Rec as openfin8 recipient
    participant O as Simul8:Openbanking
    participant DB as openbanking schema
    Rec->>O: GET /fdx/v6/accounts
    O->>O: build the seeded accounts document
    O->>DB: INSERT openbanking.runs
    DB-->>O: run id
    O-->>Rec: 200 { accounts: [ ... ] }
```

## 3. Data Model

```mermaid
erDiagram
    SIMULATORS {
        uuid id PK
        uuid env_id
        text simulator
    }
    SCENARIOS {
        uuid id PK
        uuid env_id
        text simulator
        jsonb script
    }
    RUNS {
        uuid id PK
        uuid env_id
        text simulator
        jsonb request
        jsonb response
    }
    SIMULATORS ||--o{ RUNS : "records"
```

## 4. API Surface

| Endpoint | Protocol | Auth |
|---|---|---|
| `GET /fdx/v6/accounts` | Accounts list | M2M / caller token |
| `GET /fdx/v6/accounts/{id}` | Account detail | M2M / caller token |
| `GET /fdx/v6/accounts/{id}/transactions` | Transactions | M2M / caller token |
| `GET /fdx/v6/accounts/{id}/payment-networks` | Payment networks | M2M / caller token |
| `GET /fdx/v6/customers` | Customers list | M2M / caller token |
| `GET /fdx/v6/consents/{id}` | Consent introspection | M2M / caller token |
| `PUT /fdx/v6/consents/{id}/revocation` | Consent revocation | M2M / caller token |
| `POST /fdx/v6/transfers` | Money movement | M2M / caller token |
| `GET /fdx/v6/capability` | Capability announcement | public |
| `GET /fdx/v6/availability` | Availability | public |
| `GET /v1/health` | Liveness | public |

## 5. Cross-Cutting Concerns

- **Tenant isolation**: RLS `ENABLE` + `FORCE` on every table.
- **Run recording**: every simulated interaction writes one `openbanking.runs`
  row.
- **Determinism**: the seeded customer and documents are fixed.

## 6. Failure Modes & Recovery

- An account id other than the seeded one answers 404.
- A transfer scene outside accepted/rejected is refused 422.

## 7. Concurrency & Performance Model

The FDX documents are pure and lock-free.

## 8. Invariants, Insecure-Defaults Rejected, Unsafe Rationale

1. Every FDX document is deterministic.
2. The field vocabulary is the FDX v6 set the recipient reads.
3. No table has RLS without `FORCE`.

## 9. Testing Strategy

The unit tests cover the seeded account vocabulary, the accounts document, the
consent document, the capability announcement and the payment networks
(5 tests).

## 10. Open Questions

- Whether an environment needs the OBL (UK/EU) provider routes beyond the FDX
  v6 provider surface.
