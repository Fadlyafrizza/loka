# Instructions for coding agents

Before changing code, read `README.md`, `openspec/config.yaml`, and the active change under `openspec/changes/`. Check the actual Cargo manifests and source files; the documents describe intent, while the repository shows what is implemented today.

## Project boundaries

- Keep the existing `gpui-kit` desktop UI and build on the current dashboard unless the user asks for a redesign. Do not replace the UI framework as a convenience.
- Keep the relay ignorant of message plaintext and client secret keys. It routes room/control traffic and opaque encrypted frames only.
- Do not implement cryptographic primitives or invent a protocol. The intended Noise implementation is `snow`; check its current API and the project design before changing that choice.
- The invite code identifies a room; it is not an encryption key or proof of peer identity.
- Message history is local to each client. The agreed MVP does not persist messages on the relay and does not queue messages for offline users.
- Do not add PostgreSQL, accounts, group chat, attachments, offline delivery, or Windows support to the MVP without updating the spec and getting the user's direction.
- Do not place credentials, private keys, connection secrets, or real message content in source control or logs.

## Collaboration

- Keep changes focused on the active OpenSpec tasks. Preserve unrelated user work.
- Explain Rust and architecture changes in beginner-friendly terms; split work into small crate-level pieces that teammates can review.
- If implementation details conflict with a product decision or an open question in `design.md`, ask the user instead of silently choosing.
- Update the OpenSpec change when scope or behavior changes. Do not mark a task complete unless its stated acceptance condition has been checked.

