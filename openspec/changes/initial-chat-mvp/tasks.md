## 1. Preserve and establish the client shell

- [ ] 1.1 Inspect the current client dashboard and keep the existing GPUI Kit visual foundation.
- [ ] 1.2 Add the chat/pairing screen states: create invite, enter invite, connecting, chat, disconnected, and error.

## 2. Define the wire protocol and relay

- [ ] 2.1 Define versioned serializable control and opaque-frame types in `crates/protocol`.
- [ ] 2.2 Implement the Axum WebSocket endpoint and in-memory two-client room routing in `crates/relay`.
- [ ] 2.3 Reject a third active client in a full room and do not retain room messages after disconnect.

## 3. Connect clients and establish E2EE

- [ ] 3.1 Add the client WebSocket connection and route relay events into the GPUI client state without blocking the UI.
- [ ] 3.2 Implement the Noise handshake and transport session with `snow` in the client; keep secret keys out of relay/protocol code.
- [ ] 3.3 Decide and implement peer-key verification UX before presenting a peer as authenticated.
- [ ] 3.4 Send/receive text only as encrypted frames; show a clear failure state for disconnects and decryption errors.

## 4. Store client-local history

- [ ] 4.1 Add SQLite persistence for each client's sent and received messages.
- [ ] 4.2 Load local conversation history on startup and document that it is not encrypted at rest in the MVP.

## 5. Prepare the two-laptop demo

- [ ] 5.1 Document local relay/client startup for the same-laptop fallback.
- [ ] 5.2 Deploy the relay to an approved publicly reachable host and verify a two-laptop cross-network demo.
- [ ] 5.3 Document setup, limitations, and the demo flow; keep Windows outside the MVP unless Linux is complete early.

