use crate::core::state::os_platform::OsPlatform;
use crate::version::GENART_VERSION;
use chrono::{DateTime, Utc};

#[derive(Clone, Debug)]
pub struct GenArtPlatformInfo {
  pub genart_version: String,
  
  pub os_platform: GenArtOs,
  pub os_version: String,
  
  pub build_timestamp: DateTime<Utc>,
  
  pub git_commit_id: Option<String>,
  pub git_commit_short_id: Option<String>,
  pub git_commit_timestamp: Option<DateTime<Utc>>,
}

#[derive(Copy, Clone, Debug)]
pub enum GenArtOs {
  Windows,
  MacOS,
  Linux,
  Unknown,
}

impl GenArtPlatformInfo {
  
  pub fn get() -> Self {
    let build_timestamp = build_metadata::build_timestamp();
    let git_commit_id = build_metadata::git_commit_id().map(|s| s.to_string());
    let git_commit_short_id = build_metadata::git_commit_short_id().map(|s| s.to_string());
    let git_commit_timestamp = build_metadata::git_commit_timestamp();

    let os_info = os_info::get();
    
    let maybe_os_version = Some(os_info.version().to_string())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string());
    
    Self {
      genart_version: GENART_VERSION.to_string(),
      os_platform: match OsPlatform::maybe_get() {
        Some(OsPlatform::Linux) => GenArtOs::Linux,
        Some(OsPlatform::MacOs) => GenArtOs::MacOS,
        Some(OsPlatform::Windows) => GenArtOs::Windows,
        None => GenArtOs::Unknown,
      },
      os_version: maybe_os_version,
      build_timestamp,
      git_commit_id,
      git_commit_short_id,
      git_commit_timestamp,
    }
  }
}

impl GenArtOs {
  pub fn as_str(&self) -> &'static str {
    match self {
      GenArtOs::Windows => "windows",
      GenArtOs::MacOS => "macos",
      GenArtOs::Linux => "linux",
      GenArtOs::Unknown => "unknown",
    }
  }
}
