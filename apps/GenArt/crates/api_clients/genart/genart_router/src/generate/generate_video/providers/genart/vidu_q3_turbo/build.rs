use enums::common::generation::common_video_model::CommonVideoModel as CommonVideoModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::providers::genart::build_common::{
  build_genart_omni_video_request, SupportedResolutions, UltraWideSupport,
};
use crate::generate::generate_video::providers::genart::vidu_q3_turbo::request::GenArtViduQ3TurboRequestState;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

pub fn build_genart_vidu_q3_turbo(builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, GenArtRouterError> {
  let state = build_genart_vidu_q3_turbo_state(builder)?;
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::GenArtViduQ3Turbo(state)))
}

pub(crate) fn build_genart_vidu_q3_turbo_state(builder: GenerateVideoRequestBuilder) -> Result<GenArtViduQ3TurboRequestState, GenArtRouterError> {
  // Vidu Q3 Turbo supports `audio` — preserve it so cost can read it back.
  // build_genart_omni_video_request hardcodes generate_audio = None on its output.
  let generate_audio = builder.generate_audio;
  let mut request = build_genart_omni_video_request(
    builder,
    CommonVideoModelEnum::ViduQ3Turbo,
    SupportedResolutions::Full,
    UltraWideSupport::Unsupported,
  )?;
  request.generate_audio = generate_audio;
  Ok(GenArtViduQ3TurboRequestState { request })
}
