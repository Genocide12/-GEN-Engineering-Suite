use enums::common::generation::common_video_model::CommonVideoModel as CommonVideoModelEnum;

use crate::client::request_mismatch_mitigation_strategy::RequestMismatchMitigationStrategy;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::errors::client_error::ClientError;
use crate::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use crate::generate::generate_video::providers::genart::build_common::{
  build_genart_omni_video_request, SupportedResolutions, UltraWideSupport,
};
use crate::generate::generate_video::providers::genart::seedance_1p0_lite::request::GenArtSeedance10LiteRequestState;
use crate::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

pub fn build_genart_seedance_1p0_lite(mut builder: GenerateVideoRequestBuilder) -> Result<VideoGenerationDraftOrRequest, GenArtRouterError> {
  // Seedance 1.0 Lite accepts only {5, 10} seconds; pre-plan so cost parity holds.
  let strategy = builder.request_mismatch_mitigation_strategy;
  let final_duration = plan_seedance_1p0_lite_duration(builder.duration_seconds, strategy)?;
  builder.duration_seconds = final_duration;

  let request = build_genart_omni_video_request(
    builder,
    CommonVideoModelEnum::Seedance10Lite,
    // The model serves 480p/720p/1080p; 1080p must plan (and price) as 1080p.
    SupportedResolutions::Full,
    UltraWideSupport::Supported,
  )?;
  let state = GenArtSeedance10LiteRequestState { request };
  Ok(VideoGenerationDraftOrRequest::Request(VideoGenerationRequest::GenArtSeedance10Lite(state)))
}

fn plan_seedance_1p0_lite_duration(
  duration_seconds: Option<u16>,
  strategy: RequestMismatchMitigationStrategy,
) -> Result<Option<u16>, GenArtRouterError> {
  match duration_seconds {
    None => Ok(None),
    Some(5) | Some(10) => Ok(duration_seconds),
    Some(other) => match strategy {
      RequestMismatchMitigationStrategy::ErrorOut => {
        Err(GenArtRouterError::Client(ClientError::ModelDoesNotSupportOption {
          field: "duration_seconds",
          value: format!("{}", other),
        }))
      }
      RequestMismatchMitigationStrategy::PayMoreUpgrade => Ok(Some(10)),
      RequestMismatchMitigationStrategy::PayLessDowngrade => Ok(Some(5)),
    },
  }
}
