use enums::common::generation::common_video_model::CommonVideoModel as CommonVideoModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::providers::genart::build_common::{
  build_genart_omni_video_request, SupportedResolutions, UltraWideSupport,
};
use crate::generate::generate_video::providers::genart::kling_2_6_pro::request::GenArtKling2p6ProRequestState;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

pub fn build_genart_kling_2_6_pro(builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, GenArtRouterError> {
  // Kling 2.6 Pro supports `generate_audio` — preserve it so cost can read it back.
  // build_genart_omni_request hardcodes generate_audio = None on its output,
  // so we extract before, build, then restore.
  let generate_audio = builder.generate_audio;
  let mut request = build_genart_omni_video_request(
    builder,
    CommonVideoModelEnum::Kling2p6Pro,
    SupportedResolutions::Full,
    UltraWideSupport::Unsupported,
  )?;
  request.generate_audio = generate_audio;
  let state = GenArtKling2p6ProRequestState { request };
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::GenArtKling2p6Pro(state)))
}
