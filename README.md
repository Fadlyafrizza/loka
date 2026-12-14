# Loka

Desktop one-to-one chat prototype with an internet relay.

## Workspace

- `crates/client`: GPUI desktop application.
- `crates/relay`: Axum WebSocket relay. Rooms and connected clients are in memory for the MVP.
- `crates/protocol`: shared wire/message types only. Keep Noise keys and encryption state inside the client, never in the relay.

The MVP is Linux-first, text-only, online-only, and has one-to-one invite-code pairing. Message history belongs on the client. The relay must forward opaque encrypted payloads and must not receive plaintext message bodies.

## Local development

The first milestone is to run the relay and connect two local clients. Start with the protocol handshake and message path before polishing the interface or adding server persistence.

