# Simul8:Openbanking - the open-finance provider surface

The outside-world FDX v6 provider surface the open-finance vertical's
data-recipient journey reads.

## What it stands in for

- **The FDX v6 provider** - accounts, account detail, transactions, payment
  networks, customers, consent introspection, consent revocation, transfers,
  capability and availability
- A deterministic seeded customer and chequing account

## How an environment adopts it

A provider profile's `fdx_base_url` points at the simulator. The open-finance
recipient's consent, account and payment code is unchanged.

## What it guarantees

The seeded world is stable: the same consent reads the same accounts and
transactions on every call, so a consent journey can be asserted end to end.
The provider answers only for the data it seeds - it never invents an account
or a customer.

## Full documentation

- [Architecture (DDD)](design)
- [Business rules (BRD)](business)
- [Security](security)
- [Overview (repo README)](/docs/reference/openbanking/)
