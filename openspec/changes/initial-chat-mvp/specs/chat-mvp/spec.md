## ADDED Requirements

### Requirement: Two users pair through an invite code
The client and relay SHALL support one-to-one pairing through a temporary invite code without requiring user accounts.

#### Scenario: A second user joins an available room
- **WHEN** one client creates a room and another client joins using its invite code
- **THEN** the relay connects the two clients in the same room
- **AND** the clients can begin their peer-authentication and secure-session flow

#### Scenario: A third user attempts to join a full room
- **WHEN** two clients are already connected to a room
- **THEN** the relay rejects another client joining that room
- **AND** the existing clients remain connected

### Requirement: Message content is end-to-end encrypted
The clients SHALL establish a Noise session using the `snow` implementation and encrypt message content before it reaches the relay. The relay SHALL forward opaque handshake and encrypted-message frames without decrypting, logging, or storing message content or client secret keys.

#### Scenario: Online recipient receives a text message
- **WHEN** a paired sender sends a text message while both clients are online
- **THEN** the sender encrypts the message before transmission
- **AND** the relay forwards the opaque frame to the paired recipient
- **AND** the recipient decrypts and displays the message

#### Scenario: A client reconnects to a relay
- **WHEN** a client joins a room through a relay that does not possess the peer's accepted identity key
- **THEN** the client does not silently trust a substituted peer key
- **AND** the client provides a verification step before treating the peer identity as authenticated

### Requirement: MVP messaging is online-only
The relay SHALL forward messages only to a connected recipient and SHALL NOT persist or queue messages for offline delivery.

#### Scenario: Recipient is offline
- **WHEN** the recipient is not connected to the room
- **THEN** the sender is informed that the message cannot currently be delivered
- **AND** the relay does not retain the message for later delivery

### Requirement: Each client keeps its own local history
The client SHALL store sent and received chat messages in a local SQLite database. The relay SHALL NOT store chat history. Local history is not encrypted at rest in the MVP.

#### Scenario: User reopens a local conversation
- **WHEN** the client is restarted after messages were stored locally
- **THEN** the user can view that client's local conversation history
- **AND** the history is not fetched from the relay

### Requirement: Linux is the MVP desktop target
The client SHALL provide the chat flow on Linux using the existing GPUI Kit foundation. Windows support is a stretch goal and SHALL NOT delay the Linux MVP.

#### Scenario: Client starts on Linux
- **WHEN** the user launches the Linux client
- **THEN** the client opens a desktop window and exposes the chat/pairing flow

