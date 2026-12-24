//! What the game and the telemetry server say to each other about a duel being
//! played. (Apart from the sending, which the server is built without.)

use std::time::Duration;

/// Where the game sends to.
pub const ROUTE: &str = "/v1/live/send";
/// What the server answers a good token with.
pub const OK: &str = "ok";

/// The server closes with: the token is no good (any more).
pub const CLOSE_TOKEN: u16 = 4401;
/// It won't have this duel (not a log, another player's, too long).
pub const CLOSE_REFUSED: u16 = 4403;
/// The player began another duel, or came back on another connection.
pub const CLOSE_REPLACED: u16 = 4409;
/// Too many at once: later, maybe.
pub const CLOSE_BUSY: u16 = 4429;

/// How often something is sent, if only an empty message.
pub const BEAT: Duration = Duration::from_secs(20);
