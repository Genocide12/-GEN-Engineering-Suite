//! Shared resolve helpers for the GenArt audio provider.
//!
//! GenArt only accepts media file tokens — raw URLs are rejected.

use tokens::tokens::media_files::MediaFileToken;

use crate::api::audio_list_ref::AudioListRef;
use crate::api::image_list_ref::ImageListRef;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::client_error::ClientError;

pub(super) fn resolve_audio_list_ref(
  audio_list_ref: Option<AudioListRef>,
) -> Result<Option<Vec<MediaFileToken>>, GenArtRouterError> {
  match audio_list_ref {
    None => Ok(None),
    Some(AudioListRef::MediaFileTokens(tokens)) => Ok(Some(tokens)),
    Some(AudioListRef::Urls(_)) => {
      Err(GenArtRouterError::Client(ClientError::GenArtOnlySupportsMediaTokens))
    }
  }
}

pub(super) fn resolve_image_list_ref(
  image_list_ref: Option<ImageListRef>,
) -> Result<Option<Vec<MediaFileToken>>, GenArtRouterError> {
  match image_list_ref {
    None => Ok(None),
    Some(ImageListRef::MediaFileTokens(tokens)) => Ok(Some(tokens)),
    Some(ImageListRef::Urls(_)) => {
      Err(GenArtRouterError::Client(ClientError::GenArtOnlySupportsMediaTokens))
    }
  }
}
