use enums::common::generation::common_video_model::CommonVideoModel as CommonVideoModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::providers::genart::build_common::{
  build_genart_omni_video_request, SupportedResolutions, UltraWideSupport,
};
use crate::generate::generate_video::providers::genart::kling_2_1_master::request::GenArtKling21MasterRequestState;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

pub fn build_genart_kling_2_1_master(builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_video_request(
    builder,
    CommonVideoModelEnum::Kling21Master,
    SupportedResolutions::Full,
    UltraWideSupport::Unsupported,
  )?;
  let state = GenArtKling21MasterRequestState { request };
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::GenArtKling21Master(state)))
}
