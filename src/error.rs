//! Error types for the Bevy plugin.

use serde::{ser::Serializer, Serialize};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error(transparent)]
  Io(#[from] std::io::Error),

  #[cfg(mobile)]
  #[error(transparent)]
  PluginInvoke(#[from] tauri::plugin::mobile::PluginInvokeError),

  /// Bevy runtime error.
  #[error("Bevy runtime error: {0}")]
  Bevy(String),

  /// Viewport not found.
  #[error("Viewport not found: {0}")]
  ViewportNotFound(String),

  /// Bevy runtime is not ready yet.
  #[error("Bevy runtime is not ready")]
  BevyNotReady,

  /// Mutex lock was poisoned.
  #[error("Lock poisoned: {0}")]
  LockPoisoned(String),

  /// Invalid viewport configuration.
  #[error("Invalid viewport configuration: {0}")]
  InvalidViewport(String),

  /// Window not found.
  #[error("Window not found: {0}")]
  WindowNotFound(String),
}

impl Serialize for Error {
  fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_str(self.to_string().as_ref())
  }
}
