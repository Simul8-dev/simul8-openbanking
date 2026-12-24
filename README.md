# Simul8:Openbanking

**Website: [simul8.sentin8.dev](https://simul8.sentin8.dev/)** - the product
pages, the per-service design of record, and the security model.

The open-finance data recipient outside world (DATA-6).

## 1. Summary

Simul8:Openbanking serves the outside-world FDX v6 provider surface the
open-finance vertical's data-recipient journey reads:

- the **FDX v6 provider**: accounts, account detail, transactions, payment
  networks, customers, consent introspection, consent revocation, transfers,
  capability and availability;
- a deterministic seeded customer and chequing account.

## 2. Motivation

`openfin8` is the data recipient of the open-finance vertical: it starts a
consent through the provider's OAuth ceremony and then reads the provider's
public FDX v6 surface. None of those providers exists in a sandbox.
Simul8:Openbanking is that provider as its own service, reached by pointing a
provider profile's `fdx_base_url` at the simulator.

## 3. Architecture & High-Level Design

```mermaid
graph TD
    RECIP["openfin8:* recipient"] -->|"FDX v6 GET /fdx/v6/accounts..."| P["fdx"]
    RECIP -->|"consent introspection / revocation"| P
    RECIP -->|"transfer initiation"| P
    P --> RUN[("openbanking.runs")]
    OP["operator console / Dash"] --> MGMT["shared management surface"]
```

## 4. Key Traits and Data Structures

- **The seeded customer and account**: `SEEDED_CUSTOMER_ID`,
  `SEEDED_ACCOUNT_ID`, the FDX v6 vocabulary (`accountType`,
  `accountNumberDisplay`, `currency.currencyCode`, `currentBalance`).
- **The documents**: `accounts_document`, `payment_networks_document`,
  `customers_document`, `consent_document`, `capability_document` - the exact
  shapes the openfin8 core reads.
- **The consent**: `ACTIVE` status with scopes and data clusters (`Accounts`,
  `Transactions`, `Customers`), revoked on `PUT /fdx/v6/consents/{id}/revocation`.
- **The transfer**: accepted or rejected per the scene.

## 5. Rationale, Trade-offs, and Alternatives

- **Why the FDX field vocabulary is copied exactly**: the recipient reads
  `accountType` / `accountNumberDisplay`; a different spelling would be a
  different wire.
- **Why a seeded world**: the same request must always answer the same
  document, so a sandbox journey is reproducible.

## 6. Internal Implementation & Invariants

- Every FDX document is deterministic.
- An account id other than the seeded one is answered 404.
- A transfer scene outside accepted/rejected is refused 422.
- Every interaction is recorded in the run log and audit journal.

## 7. Unresolved Questions / Future Designs

- The OBL (UK/EU) wire is modelled as the `obl-provider` simulator id; its
  bespoke routes are deferred until an openfin8-uk/eu consumer needs them.
