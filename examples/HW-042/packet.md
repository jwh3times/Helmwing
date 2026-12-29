# P-02 · HW-042 · Payments

Workspace accounting, spec 1, plan 1, task T2. Edit transfers-api only, starting at 2222222222222222222222222222222222222222. Consume Transfer v1 from shared-contracts at 5555555555555555555555555555555555555555.

Reject self-approval before changing state. AC-01 requires HTTP 403, pending state, no approval event and the web action hidden. AC-02 allows a different authorized approver exactly once with both IDs in the event. Decision D1 means role permission cannot override separation of duties.

Do not redesign sign-in or deploy services. Expected checks are authorization, deny-self and allow-other. Ask Payments about scope changes. This packet provides instructions only. Return the candidate commit and any outstanding questions. The operator controls disclosure and actual permissions.
