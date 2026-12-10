use enums::common::generation::common_video_model::CommonVideoModel as CommonVideoModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::providers::genart::build_common::{
  build_genart_omni_video_request, SupportedResolutions, UltraWideSupport,
};
use crate::generate::generate_video::providers::genart::veo_3::request::GenArtVeo3RequestState;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

pub fn build_genart_veo_3(builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, GenArtRouterError> {
  // Veo 3 cost depends on raw user-requested duration (v1's `duration_seconds_raw`)
  // and on generate_audio — both survive omni-gen unchanged because their values
  // are within omni-gen's accepted ranges. We just preserve generate_audio
  // through the helper, then read both fields in cost.rs.
  let generate_audio = builder.generate_audio;
  let mut request = build_genart_omni_video_request(
    builder,
    CommonVideoModelEnum::Veo3,
    SupportedResolutions::Full,
    UltraWideSupport::Unsupported,
  )?;
  request.generate_audio = generate_audio;
  let state = GenArtVeo3RequestState { request };
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::GenArtVeo3(state)))
}
