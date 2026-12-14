# Proposal

## Why

The team needs a desktop mini-project with a compelling two-laptop demo that remains small enough for a beginner-heavy group to deliver in 6–7 weeks. A one-to-one encrypted chat gives the demo a clear interaction while creating concrete client, network, and local-storage responsibilities.

## What Changes

- Turn the current GPUI Kit client scaffold into a one-to-one text chat client.
- Add an Axum WebSocket relay that pairs two online clients with an invite code and forwards opaque encrypted frames.
- Define shared wire/control message types in `loka-protocol`.
- Establish a Noise session in the clients using the `snow` crate.
- Store each user's chat history in local SQLite; do not persist or queue messages on the relay.
- Document Linux setup, public-relay demo, and same-laptop fallback.

## Capabilities

### New Capabilities

- `chat-mvp`: One-to-one invite pairing, end-to-end encrypted text messaging, and per-client local history.

### Modified Capabilities

None.

## Impact

- Workspace crates: `crates/client`, `crates/relay`, and `crates/protocol`.
- Client dependencies are currently `gpui-kit` and `rust-embed`; relay and protocol have no application dependencies yet. Add only dependencies required by the implementation.
- Axum/Tokio/WebSocket and Noise/snow are planned, not yet implemented in the relay/protocol placeholders.
- Public demo deployment needs a reachable relay host. Azure or Oracle are candidate hosts, not an established deployment decision.
- No server database is needed for the agreed online-only MVP.

