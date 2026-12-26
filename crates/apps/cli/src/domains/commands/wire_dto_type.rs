use serde::Serialize;

/// Wire JSON representation of a discovered session handle.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct SessionHandleDto {
    pub key: String,
    pub harness: &'static str,
    pub native_id: String,
    pub project: String,
}

/// Wire JSON representation of a non-fatal scan warning.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct WarningDto {
    pub harness: &'static str,
    pub path: String,
    pub detail: String,
}

/// Wire JSON output of `ygg sessions --json`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct SessionsOutputDto {
    pub sessions: Vec<SessionHandleDto>,
    pub warnings: Vec<WarningDto>,
}

/// Wire JSON representation of one turn (lossless prompt and reply).
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct TurnDto {
    pub id: u64,
    pub prompt: String,
    pub reply: String,
}

/// Wire JSON output of `ygg show <key> --json`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ShowOutputDto {
    pub handle: SessionHandleDto,
    pub session_id: u64,
    pub turns: Vec<TurnDto>,
}
