## Context

The Cargo workspace already contains a GPUI Kit client dashboard. The relay prints a placeholder message, and the protocol crate has no wire types yet. The repository is therefore an early scaffold, not a working chat implementation.

The product is a Linux-first, one-to-one desktop chat for a five-person beginner-heavy team with 6–7 weeks. The main demo uses two Linux laptops on different networks. A local relay and two client instances on one laptop are the fallback.

## Goals / Non-Goals

**Goals:**
- Deliver one-to-one text messages while both clients are online.
- Pair clients using an invite code without user accounts.
- Encrypt message content end-to-end; the relay forwards ciphertext and does not hold client secrets.
- Keep a local history on each client.
- Preserve the existing GPUI Kit dashboard foundation.

**Non-Goals:**
- Server-side message storage, offline delivery, account registration, group chat, attachments, voice/video calls, or multi-device synchronization.
- Claim production-grade security or equivalence to Signal.
- Windows support as an MVP requirement.

## Decisions

### Workspace responsibilities

- `loka-client`: GPUI Kit UI, connection lifecycle, Noise handshake/session, and SQLite history.
- `loka-relay`: Axum WebSocket endpoint, temporary invite-room state, and forwarding between the two active sockets.
- `loka-protocol`: serializable control/wire message types only. It must not own client private keys or decrypt message frames.

### Message path

1. The first client asks the relay for a temporary invite code.
2. The second client joins that room with the code. The relay allows at most two active clients in a room.
3. Clients exchange Noise handshake frames through WebSocket and establish a session locally.
4. The sender encrypts text before sending it. The relay routes opaque frames; the recipient decrypts and displays the text.
5. Each client stores its own sent/received history in SQLite. The relay stores no message history.

The invite code is routing information, not a secret key. Noise peer identity verification is needed to protect against a relay that substitutes keys; the exact safety-number/QR interaction must be decided before claiming authenticated peer identity. Do not omit this issue silently.

### Security and transport

- Use the Noise Protocol through `snow`; do not create custom cryptographic primitives or message-encryption schemes.
- Use WSS/TLS for a public relay in addition to Noise. Transport TLS does not replace E2EE.
- The relay may see room membership, IP addresses, timing, and message sizes, but not plaintext content or Noise session keys.
- Local message history is stored without additional at-rest encryption for the MVP. Explain this limitation in project documentation.

### Persistence and connectivity

- Relay room state is in memory and disappears when room/client sessions end.
- Both users must be online together. There is no offline queue or server-side persistence.
- Client SQLite contains local history only.
- Azure or Oracle may host a public demo relay after access and cost/quota are confirmed. A local relay remains the demo fallback.

## Risks / Trade-offs

- GPUI is pre-1.0 and the existing GPUI Kit is already in use. Pin resolved versions and avoid a UI-framework migration during the MVP.
- E2EE requires correct handshake state, peer-key verification, and safe key handling; the relay demo must not be used to claim production-grade security.
- Public hosting and cross-network firewall behavior can consume schedule. Prove the local WebSocket path early, then test a public relay as soon as possible.
- The exact identity verification UX, invite-code lifetime/entropy, and relay abuse limits remain open decisions. Resolve them before implementing those behaviors.

