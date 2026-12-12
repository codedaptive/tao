# 0043. The spec follows the public surface

- Date: 2026-12-11. Pending: built after `ccting interface` ships in Ting.
- Decided by: Bob, 2026-12-11, through creator #7872: one written document per repository. A zone's interface
  promises (what a call guarantees, what it refuses, what other zones may rely on) are sections of its SPEC, and no
  INTERFACE file is written by hand. Ting generates the public surface (names and signatures) from the code. Tao's
  part is two rules. First, a change whose `ccting interface --diff` is not empty carries an ADR and a SPEC section
  for the changed items. Second, a SPEC section naming a public item that no longer exists is a finding. The rule
  ids, their set and their shape are the designer's calls.
- Spec change: SPEC-baseline, "house@3: the spec follows the public surface (pending)". It adds two ting rules,
  `tm-change-public-without-spec` and `tm-spec-names-gone-item`.

## Why
- A hand-written INTERFACE file is a second copy of what the code already says, and it drifts. Ting can read the
  names and signatures from the code. What only a person can write is the promise, and that belongs in the SPEC
  beside the rest of the zone's design.
- So the check runs the other way: when the public surface changes, the change must say why (an ADR) and what is
  promised (a SPEC section). When a public item is gone, a SPEC section that still names it is stale.
- Both rules ask Ting what is public, so both are ting rules. They are NotAvailable until a Ting adapter exists,
  never clean (SPEC-engines, ting).
- Tao has no INTERFACE files, so nothing is moved.
