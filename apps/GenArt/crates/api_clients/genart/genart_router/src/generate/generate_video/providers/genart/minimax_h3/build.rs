use enums::common::generation::common_video_model::CommonVideoModel as CommonVideoModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::providers::genart::build_common::{
  build_genart_omni_video_request, SupportedResolutions, UltraWideSupport,
};
use crate::generate::generate_video::providers::genart::minimax_h3::request::GenArtMinimaxH3RequestState;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

pub fn build_genart_minimax_h3(builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, GenArtRouterError> {
  let state = build_genart_minimax_h3_state(builder)?;
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::GenArtMinimaxH3(state)))
}

pub(crate) fn build_genart_minimax_h3_state(builder: GenerateVideoRequestBuilder) -> Result<GenArtMinimaxH3RequestState, GenArtRouterError> {
  let request = build_genart_omni_video_request(
    builder,
    CommonVideoModelEnum::MinimaxH3,
    SupportedResolutions::Full,
    UltraWideSupport::Supported,
  )?;
  Ok(GenArtMinimaxH3RequestState { request })
}
