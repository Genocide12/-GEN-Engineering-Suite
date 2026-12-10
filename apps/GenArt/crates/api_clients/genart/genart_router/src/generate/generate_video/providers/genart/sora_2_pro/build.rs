use enums::common::generation::common_video_model::CommonVideoModel as CommonVideoModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::providers::genart::build_common::{
  build_genart_omni_video_request, SupportedResolutions, UltraWideSupport,
};
use crate::generate::generate_video::providers::genart::sora_2::build::plan_sora_2_duration;
use crate::generate::generate_video::providers::genart::sora_2_pro::request::GenArtSora2ProRequestState;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

pub fn build_genart_sora_2_pro(mut builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, GenArtRouterError> {
  // Sora 2 Pro: same duration constraints as Sora 2 ({4,8,12}); reuse helper.
  let strategy = builder.request_mismatch_mitigation_strategy;
  let final_duration = plan_sora_2_duration(builder.duration_seconds, strategy)?;
  builder.duration_seconds = final_duration;

  let request = build_genart_omni_video_request(
    builder,
    CommonVideoModelEnum::Sora2Pro,
    SupportedResolutions::Full,
    UltraWideSupport::Unsupported,
  )?;
  let state = GenArtSora2ProRequestState { request };
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::GenArtSora2Pro(state)))
}
