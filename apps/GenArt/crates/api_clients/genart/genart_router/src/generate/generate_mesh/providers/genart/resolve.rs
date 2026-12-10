//! Shared resolve helpers for the GenArt mesh provider.
//!
//! GenArt only accepts media file tokens — raw URLs are rejected.

use tokens::tokens::media_files::MediaFileToken;

use crate::api::image_list_ref::ImageListRef;
use crate::api::image_ref::ImageRef;
use crate::api::mesh_ref::MeshRef;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::client_error::ClientError;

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

pub(super) fn resolve_image_ref(
  image_ref: Option<ImageRef>,
) -> Result<Option<MediaFileToken>, GenArtRouterError> {
  match image_ref {
    None => Ok(None),
    Some(ImageRef::MediaFileToken(token)) => Ok(Some(token)),
    Some(ImageRef::Url(_)) => {
      Err(GenArtRouterError::Client(ClientError::GenArtOnlySupportsMediaTokens))
    }
  }
}

pub(super) fn resolve_mesh_ref(
  mesh_ref: Option<MeshRef>,
) -> Result<Option<MediaFileToken>, GenArtRouterError> {
  match mesh_ref {
    None => Ok(None),
    Some(MeshRef::MediaFileToken(token)) => Ok(Some(token)),
    Some(MeshRef::Url(_)) => {
      Err(GenArtRouterError::Client(ClientError::GenArtOnlySupportsMediaTokens))
    }
  }
}
